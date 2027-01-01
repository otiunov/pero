//! Case 28: no answer of the API carries the member (specification, V1, and the answer D of
//! section 6).

use pero_contracts::api::{RunDetail, RunShowRequest, RunSummary, encode_response};
use pero_contracts::state::{RunState, RunStatus, StateFile};

use crate::examples::{c3, x2};
use crate::values::{C1, D, MEMBER, X2_ROOT, YAML};

#[test]
fn case_28_the_views_and_the_answer_of_run_show_do_not_take_the_member() {
    assert_eq!(D.len(), 575, "D of the specification");
    assert!(!D.contains(MEMBER), "D of the specification");
    assert!(!D.contains(X2_ROOT), "D of the specification");
    assert_eq!(YAML.matches('\n').count(), 7, "the workflow of section 6");
    assert!(YAML.ends_with('\n'));

    // The state: C1, running.
    let mut state = match RunState::from_json(C1.as_bytes()) {
        Ok(state) => state,
        Err(error) => panic!("C1 was not read: {error:?}"),
    };
    state.status = RunStatus::Running;

    let workflow = match pero_workflow::parse(YAML) {
        Ok(workflow) => workflow,
        Err(error) => panic!("the workflow of section 6 does not read: {error:?}"),
    };

    // Two contexts that differ only in the member.
    let with_member = x2();
    let without_member = c3();
    assert_eq!(with_member.source_root.as_deref(), Some(X2_ROOT));
    assert_eq!(without_member.source_root, None);
    assert_ne!(with_member, without_member);

    let summary_with = RunSummary::new(&state, &with_member);
    let summary_without = RunSummary::new(&state, &without_member);
    assert_eq!(summary_with, summary_without);

    let detail_with = RunDetail::new(&state, &with_member, &workflow, Vec::new());
    let detail_without = RunDetail::new(&state, &without_member, &workflow, Vec::new());
    assert_eq!(detail_with, detail_without);

    for (name, detail) in [("X2", detail_with), ("C3", detail_without)] {
        let (status, body) = encode_response::<RunShowRequest>(&Ok(detail));
        assert_eq!(status, 200, "the answer for the context {name}");
        let text = match String::from_utf8(body) {
            Ok(text) => text,
            Err(error) => panic!("the answer for the context {name} is not UTF-8: {error}"),
        };
        assert_eq!(text, D, "the answer for the context {name}");
        assert_eq!(text.len(), 575);
        assert!(!text.contains(MEMBER), "{text}");
        assert!(!text.contains(X2_ROOT), "{text}");
    }
}

//! Case 58: nothing outside the scope of a request has a part in its answer (specification,
//! RL10, with RL2, RL6 and RC3; 016, B21; 013, B5 and B9). The case stands with the cases of
//! `run_list`, after case 30.
//!
//! The seed is `OUT`: `RUNS` with two groups of unusable addresses between its runs, both
//! built from `RUN_LIST_SLACK`, written `S` in the comments. `far` has `S + 1` addresses in
//! `system`, where only `carol` has a level; `near` has `S + 2` addresses in `team`, in the
//! workflow of `XR`. With the limit 1 the window is `S + 2` addresses, so `S + 1` unusable
//! addresses behind a run fill it, and `S + 2` fill it alone. The case holds for the value of
//! the constant whatever it is: no number stands in its place.
//!
//! What the case fails for: a stub that counts the unusable addresses of every space answers
//! the first walk with `[Q1]` next `far(S)`, and the walk of `alice` with `[XR]` next
//! `far(S)`, an address of a space that she may not see; a stub that keeps the space and
//! forgets the workflow of a request answers the walk for `portal-export` with `[PB]` next
//! `near(S)`, and the two for `alpha-wf` and `old-import` with no run and next `near(S + 1)`.
//!
//! The two walks with `active` rest on the points 1 and 2 of the specification, 5.7, as case
//! 28 does.

use pero_contracts::api::RunRef;

use crate::seeds::{e1, e2, e3, e4, far, near, out, pa, pb, q1, s1, xr};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, NO_RUNS, Page, Started, assert_exactly, assert_walk,
    page, page_of, sees, short, show, slack, start,
};

/// Whether an address is in the scope of a request of this caller with this `space` and this
/// `workflow` (RL2).
fn in_scope(uid: u32, of_space: Option<&str>, of_workflow: Option<&str>, address: &RunRef) -> bool {
    let space_fits = match of_space {
        Some(name) => address.space.as_str() == name,
        None => sees(uid, address.space.as_str()),
    };
    space_fits && of_workflow.is_none_or(|name| address.workflow.as_str() == name)
}

/// One walk of the case: the caller, the scope of the request as its `space` and its
/// `workflow`, whether it asks for `active`, and the answers that are expected. The limit is
/// 1 unless `limit` says otherwise.
struct Walk<'a> {
    uid: u32,
    space: Option<&'a str>,
    workflow: Option<&'a str>,
    active: bool,
    limit: usize,
    expected: Vec<Page>,
}

impl Walk<'_> {
    /// The body of the request, with its members in the order of the test cases.
    fn body(&self) -> String {
        let mut members = Vec::new();
        if let Some(name) = self.space {
            members.push(format!(r#""space":"{name}""#));
        }
        if let Some(name) = self.workflow {
            members.push(format!(r#""workflow":"{name}""#));
        }
        if self.active {
            members.push(r#""active":true"#.to_owned());
        }
        members.push(format!(r#""limit":{}"#, self.limit));
        format!("{{{}}}", members.join(","))
    }

    /// Sends the walk and compares its answers; then, for every answer, a `next` is an
    /// address of the scope of the request.
    #[track_caller]
    fn check(&self, started: &Started) -> Vec<Answer> {
        let body = self.body();
        let what = format!("the walk of {body} by the user id {}", self.uid);
        let answers = started.walk(self.uid, &body);
        assert_walk(&what, &answers, &self.expected);
        for (number, answer) in answers.iter().enumerate() {
            let what = format!("{what}, answer {}", number + 1);
            let answered = page(&what, answer);
            for address in answered.runs.iter().chain(&answered.next) {
                assert!(
                    in_scope(self.uid, self.space, self.workflow, address),
                    "{what}: {} is outside the scope of the request: {}",
                    short(address),
                    show(answer)
                );
            }
        }
        answers
    }
}

/// A page with one run whose `next` is that run: a full answer of the limit 1.
fn full(run: &RunRef) -> Page {
    page_of(std::slice::from_ref(run), Some(run))
}

/// A page with these runs and no `next`: the end of a walk.
fn end(runs: &[RunRef]) -> Page {
    page_of(runs, None)
}

#[test]
fn case_58_addresses_outside_the_scope_of_a_request_have_no_part_in_its_answer() {
    let s = slack();
    let started = start(out());
    let (xr, q1, s1, pb, pa, e1, e2, e3, e4) =
        (xr(), q1(), s1(), pb(), pa(), e1(), e2(), e3(), e4());

    // The two groups stand where the test cases say: `far` between `S1` and `PB`, `near`
    // between `PB` and `PA`, each in the list order.
    let mut order = vec![xr.clone(), q1.clone(), s1.clone()];
    order.extend((0..=s).map(far));
    order.push(pb.clone());
    order.extend((0..=s + 1).map(near));
    order.extend([pa.clone(), e1.clone(), e2.clone(), e3.clone(), e4.clone()]);
    for pair in order.windows(2) {
        assert_eq!(
            pair[0].list_order(&pair[1]),
            std::cmp::Ordering::Less,
            "{} does not follow {}: the seed OUT is not in the order of the test cases",
            short(&pair[1]),
            short(&pair[0])
        );
    }
    let mut listed = started.addresses.clone().unwrap_or_default();
    listed.sort_by(RunRef::list_order);
    assert_eq!(listed, order, "the addresses of OUT");

    // Neither group is in the scope. No answer is cut: every `next` is the address of the
    // last run of its answer.
    let clear = [
        Walk {
            uid: ERIN,
            space: None,
            workflow: None,
            active: false,
            limit: 1,
            expected: vec![full(&q1), full(&e1), end(std::slice::from_ref(&e2))],
        },
        Walk {
            uid: BOB,
            space: Some("sandbox"),
            workflow: None,
            active: false,
            limit: 2,
            expected: vec![
                page_of(&[q1.clone(), e1.clone()], Some(&e1)),
                end(std::slice::from_ref(&e2)),
            ],
        },
        Walk {
            uid: ERIN,
            space: None,
            workflow: None,
            active: true,
            limit: 1,
            expected: vec![end(std::slice::from_ref(&q1))],
        },
        Walk {
            uid: CAROL,
            space: Some("team"),
            workflow: Some("portal-export"),
            active: false,
            limit: 1,
            expected: vec![full(&pb), end(std::slice::from_ref(&pa))],
        },
        Walk {
            uid: ALICE,
            space: Some("team"),
            workflow: Some("portal-export"),
            active: false,
            limit: 1,
            expected: vec![full(&pb), end(std::slice::from_ref(&pa))],
        },
        Walk {
            uid: CAROL,
            space: Some("team"),
            workflow: Some("alpha-wf"),
            active: true,
            limit: 1,
            expected: vec![end(std::slice::from_ref(&e3))],
        },
        Walk {
            uid: ALICE,
            space: Some("team"),
            workflow: Some("old-import"),
            active: false,
            limit: 1,
            expected: vec![end(std::slice::from_ref(&e4))],
        },
    ];
    for walk in &clear {
        let answers = walk.check(&started);
        for (number, answer) in answers.iter().enumerate() {
            let what = format!(
                "the walk of {} by the user id {}, answer {}",
                walk.body(),
                walk.uid,
                number + 1
            );
            let answered = page(&what, answer);
            if let Some(next) = &answered.next {
                assert_eq!(
                    answered.runs.last(),
                    Some(next),
                    "{what}: the answer is cut: {}",
                    show(answer)
                );
            }
        }
    }
    assert_exactly(
        "dave, who has a level in no space",
        &started.list(DAVE, r#"{"limit":1}"#),
        NO_RUNS,
    );

    // `near` is in the scope and `far` is not. `near` cuts an answer, and no `next` is an
    // address of `system`.
    let cut_by_near = [
        Walk {
            uid: ALICE,
            space: None,
            workflow: None,
            active: false,
            limit: 1,
            expected: vec![
                full(&xr),
                page_of(std::slice::from_ref(&pb), Some(&near(s))),
                full(&pa),
                full(&e3),
                end(std::slice::from_ref(&e4)),
            ],
        },
        Walk {
            uid: ALICE,
            space: None,
            workflow: None,
            active: true,
            limit: 1,
            expected: vec![
                page_of(std::slice::from_ref(&xr), Some(&near(s))),
                end(std::slice::from_ref(&e3)),
            ],
        },
    ];
    for walk in &cut_by_near {
        let answers = walk.check(&started);
        for answer in &answers {
            let answered = page("a walk of alice", answer);
            assert!(
                answered
                    .next
                    .iter()
                    .all(|next| next.space.as_str() != "system"),
                "a next of a walk of alice is an address of system: {}",
                show(answer)
            );
        }
    }

    // Both groups are in the scope, and each cuts an answer.
    Walk {
        uid: CAROL,
        space: None,
        workflow: None,
        active: false,
        limit: 1,
        expected: vec![
            full(&xr),
            full(&q1),
            page_of(std::slice::from_ref(&s1), Some(&far(s))),
            page_of(std::slice::from_ref(&pb), Some(&near(s))),
            full(&pa),
            full(&e1),
            full(&e2),
            full(&e3),
            end(std::slice::from_ref(&e4)),
        ],
    }
    .check(&started);

    started.assert_unchanged();
}

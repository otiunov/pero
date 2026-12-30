//! Cases 17 to 22 and 30: `run_list` over seeds without an unusable address in the scope, and
//! the cells of the command that have no error (specification, RC3, RC5, RL1 to RL7, RL9 and
//! RG3; 013, B9 to B11; 016, B21).
//!
//! Where a case checks what a summary holds, the answer is compared with the JSON texts of
//! `values` (FS4). A case that is about which runs an answer holds compares the addresses
//! alone. No seed of these cases leads to a cut answer: none has more unusable addresses in a
//! scope than a window of the smallest limit may hold, whatever the value of the slack.

use pero_contracts::api::RunRef;

use crate::seeds::{
    base, e1, e4, hist, item, items, many, nine, none, pa, pb, q1, runs, runs_u, s1, six,
    unfinished, xr,
};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, Listed, NO_RUNS, NOBODY, Page, assert_exactly,
    assert_json, assert_page, assert_walk, page, page_of, ref_of, runs_of, show, start,
};
use crate::values::{S_E1, S_E2, S_E3, S_E4, S_PA, S_PB, S_Q1, S_S1, S_XR};

/// The nine summaries of `RUNS`, in the list order.
const ALL_NINE: [&str; 9] = [S_XR, S_Q1, S_S1, S_PB, S_PA, S_E1, S_E2, S_E3, S_E4];

/// The body `{"after":ref(a)}`, with more members before it when `head` names some.
fn after(head: &str, address: &RunRef) -> String {
    if head.is_empty() {
        format!(r#"{{"after":{}}}"#, ref_of(address))
    } else {
        format!(r#"{{{head},"after":{}}}"#, ref_of(address))
    }
}

#[test]
fn case_17_without_a_space_the_list_holds_the_runs_of_the_spaces_of_the_caller() {
    let started = start(runs());

    let all = runs_of(&ALL_NINE, None);
    assert_json("carol", &started.list(CAROL, "{}"), &all);
    assert_json("carol, with no body", &started.list(CAROL, ""), &all);
    // Who started a run is what the seed states, whoever asks: `S_XR` names `alice` for `bob`
    // and for `carol` too.
    assert_json(
        "bob",
        &started.list(BOB, "{}"),
        &runs_of(&[S_XR, S_Q1, S_PB, S_PA, S_E1, S_E2, S_E3, S_E4], None),
    );
    assert_json(
        "alice",
        &started.list(ALICE, "{}"),
        &runs_of(&[S_XR, S_PB, S_PA, S_E3, S_E4], None),
    );
    assert_json(
        "erin",
        &started.list(ERIN, "{}"),
        &runs_of(&[S_Q1, S_E1, S_E2], None),
    );
    // A caller with a level in no space.
    assert_exactly("dave", &started.list(DAVE, "{}"), NO_RUNS);
    assert_exactly("dave, with no body", &started.list(DAVE, ""), NO_RUNS);

    started.assert_unchanged();
}

#[test]
fn case_18_the_scope_is_the_space_and_the_workflow_of_the_request() {
    let started = start(runs());
    let team = runs_of(&[S_XR, S_PB, S_PA, S_E3, S_E4], None);

    let scopes: [(&str, String); 7] = [
        (r#"{"space":"team"}"#, team.clone()),
        (r#"{"space":"sandbox"}"#, runs_of(&[S_Q1, S_E1, S_E2], None)),
        (r#"{"space":"system"}"#, runs_of(&[S_S1], None)),
        (
            r#"{"space":"team","workflow":"portal-export"}"#,
            runs_of(&[S_PB, S_PA], None),
        ),
        (
            r#"{"space":"sandbox","workflow":"adhoc-report"}"#,
            runs_of(&[S_Q1, S_E1], None),
        ),
        // A workflow without a record.
        (
            r#"{"space":"team","workflow":"nightly-sync"}"#,
            runs_of(&[S_XR], None),
        ),
        (
            r#"{"space":"sandbox","workflow":"zeta-wf"}"#,
            runs_of(&[S_E2], None),
        ),
    ];
    for (body, expected) in &scopes {
        assert_json(
            &format!("carol with {body}"),
            &started.list(CAROL, body),
            expected,
        );
    }

    // A space without runs, and a name of another space.
    assert_exactly(
        "carol for archive",
        &started.list(CAROL, r#"{"space":"archive"}"#),
        NO_RUNS,
    );
    assert_exactly(
        "carol for adhoc-report of team",
        &started.list(CAROL, r#"{"space":"team","workflow":"adhoc-report"}"#),
        NO_RUNS,
    );

    // The answer of `carol` for `team`, from the same text.
    assert_json(
        "bob for team",
        &started.list(BOB, r#"{"space":"team"}"#),
        &team,
    );

    started.assert_unchanged();
}

#[test]
fn case_19_with_active_the_list_holds_only_the_runs_that_are_not_finished() {
    let started = start(runs());

    assert_json(
        "carol, active",
        &started.list(CAROL, r#"{"active":true}"#),
        &runs_of(&[S_XR, S_Q1, S_S1, S_E3], None),
    );
    // `active` false filters nothing, like no `active`.
    assert_json(
        "carol, active false",
        &started.list(CAROL, r#"{"active":false}"#),
        &runs_of(&ALL_NINE, None),
    );
    assert_json(
        "alice, active",
        &started.list(ALICE, r#"{"active":true}"#),
        &runs_of(&[S_XR, S_E3], None),
    );
    assert_json(
        "erin, active",
        &started.list(ERIN, r#"{"active":true}"#),
        &runs_of(&[S_Q1], None),
    );
    assert_exactly(
        "carol, the active runs of portal-export",
        &started.list(
            CAROL,
            r#"{"space":"team","workflow":"portal-export","active":true}"#,
        ),
        NO_RUNS,
    );
    assert_json(
        "carol, the active runs of alpha-wf",
        &started.list(
            CAROL,
            r#"{"space":"team","workflow":"alpha-wf","active":true}"#,
        ),
        &runs_of(&[S_E3], None),
    );
    started.assert_unchanged();

    // One run in each of the six statuses: `queued`, `running` and `needs_attention` are not
    // finished.
    let started = start(six());
    assert_page(
        "SIX, active",
        &started.list(ALICE, r#"{"active":true}"#),
        &[item(0), item(1), item(2)],
        None,
    );
    assert_page("SIX", &started.list(ALICE, "{}"), &items(0, 5), None);
    started.assert_unchanged();
}

#[test]
fn case_20_after_is_compared_by_the_list_order_alone() {
    let started = start(runs());
    let from_pa = runs_of(&[S_PA, S_E1, S_E2, S_E3, S_E4], None);

    assert_json(
        "after PB",
        &started.list(CAROL, &after("", &pb())),
        &from_pa,
    );
    assert_json(
        "after E1",
        &started.list(CAROL, &after("", &e1())),
        &runs_of(&[S_E2, S_E3, S_E4], None),
    );
    assert_exactly(
        "after E4, the last run",
        &started.list(CAROL, &after("", &e4())),
        NO_RUNS,
    );

    // An `after` that names no run.
    assert_json(
        "after NONE, which no seed has",
        &started.list(CAROL, &after("", &none())),
        &from_pa,
    );
    assert_json(
        "after an address before every run",
        &started.list(
            CAROL,
            r#"{"after":{"space":"aaa","workflow":"x","run_id":"2027-01-01T00-00-00Z_0000"}}"#,
        ),
        &runs_of(&ALL_NINE, None),
    );
    assert_exactly(
        "after an address behind every run",
        &started.list(
            CAROL,
            r#"{"after":{"space":"zzz","workflow":"x","run_id":"2020-01-01T00-00-00Z_0000"}}"#,
        ),
        NO_RUNS,
    );
    // Among the four runs with one run id: the space decides, then the workflow.
    assert_json(
        "after an address between E2 and E3",
        &started.list(
            CAROL,
            r#"{"after":{"space":"sandbox","workflow":"zzz","run_id":"2026-12-05T00-00-00Z_0000"}}"#,
        ),
        &runs_of(&[S_E3, S_E4], None),
    );

    // An `after` outside what the caller sees and outside the scope.
    assert_json(
        "alice, after Q1",
        &started.list(ALICE, &after("", &q1())),
        &runs_of(&[S_PB, S_PA, S_E3, S_E4], None),
    );
    assert_json(
        "erin for sandbox, after S1",
        &started.list(ERIN, &after(r#""space":"sandbox""#, &s1())),
        &runs_of(&[S_E1, S_E2], None),
    );

    // With a scope and with `active`.
    assert_json(
        "portal-export, after PB",
        &started.list(
            CAROL,
            &after(r#""space":"team","workflow":"portal-export""#, &pb()),
        ),
        &runs_of(&[S_PA], None),
    );
    assert_json(
        "active, after Q1",
        &started.list(CAROL, &after(r#""active":true"#, &q1())),
        &runs_of(&[S_S1, S_E3], None),
    );

    started.assert_unchanged();
}

#[test]
fn case_21_an_answer_holds_at_most_the_limit_which_is_50_without_one_and_never_above_500() {
    let started = start(many());

    // The addresses of the line, by their text: `item(k)` is `k` seconds before `item(0)`.
    assert_eq!(item(0).run_id.as_str(), "2026-12-01T01-00-00Z_0000");
    assert_eq!(item(1).run_id.as_str(), "2026-12-01T00-59-59Z_0000");
    assert_eq!(item(49).run_id.as_str(), "2026-12-01T00-59-11Z_0000");
    assert_eq!(item(499).run_id.as_str(), "2026-12-01T00-51-41Z_0000");

    assert_page(
        "without a limit",
        &started.list(ALICE, "{}"),
        &items(0, 49),
        Some(&item(49)),
    );
    assert_page(
        "with no body",
        &started.list(ALICE, ""),
        &items(0, 49),
        Some(&item(49)),
    );

    assert_page(
        "the limit 500",
        &started.list(ALICE, r#"{"limit":500}"#),
        &items(0, 499),
        Some(&item(499)),
    );
    assert_page(
        "the limit 500, after item(499)",
        &started.list(ALICE, &after(r#""limit":500"#, &item(499))),
        &[item(500)],
        None,
    );
    // A limit above 500 is 500.
    for body in [r#"{"limit":501}"#, r#"{"limit":4294967295}"#] {
        assert_page(
            body,
            &started.list(ALICE, body),
            &items(0, 499),
            Some(&item(499)),
        );
    }

    assert_page(
        "the limit 1",
        &started.list(ALICE, r#"{"limit":1}"#),
        &[item(0)],
        Some(&item(0)),
    );
    assert_page(
        "the limit 3, after item(10)",
        &started.list(ALICE, &after(r#""limit":3"#, &item(10))),
        &[item(11), item(12), item(13)],
        Some(&item(13)),
    );

    started.assert_unchanged();
}

/// The pages of a walk over these runs with this limit when no answer is cut: every page but
/// the last has `limit` runs and the address of its last run as `next`, and the last page has
/// the rest and no `next`. A walk over no run is one page without a run.
fn full_pages(runs: &[RunRef], limit: usize) -> Vec<Page> {
    let mut pages: Vec<Page> = runs
        .chunks(limit)
        .map(|chunk| page_of(chunk, chunk.last()))
        .collect();
    match pages.last_mut() {
        Some(last) => last.next = None,
        None => pages.push(page_of(&[], None)),
    }
    pages
}

/// In every answer a `next` is the address of the last run of its answer, and the answer then
/// has `limit` runs: no answer is cut.
#[track_caller]
fn assert_no_cut(what: &str, answers: &[Answer], limit: usize) {
    for (number, answer) in answers.iter().enumerate() {
        let what = format!("{what}, answer {}", number + 1);
        let found = page(&what, answer);
        assert!(found.runs.len() <= limit, "{what}: {}", show(answer));
        if let Some(next) = &found.next {
            assert_eq!(found.runs.last(), Some(next), "{what}: {}", show(answer));
            assert_eq!(found.runs.len(), limit, "{what}: {}", show(answer));
        }
    }
}

#[test]
fn case_22_a_seed_without_an_unusable_address_leads_to_full_answers_and_an_end() {
    let started = start(runs());
    let [xr, q1, s1, pb, pa, e1, e2, e3, e4] = nine();

    // The limit 2: five answers.
    let answers = started.walk(CAROL, r#"{"limit":2}"#);
    assert_walk(
        "the limit 2",
        &answers,
        &[
            page_of(&[xr.clone(), q1.clone()], Some(&q1)),
            page_of(&[s1.clone(), pb.clone()], Some(&pb)),
            page_of(&[pa.clone(), e1.clone()], Some(&e1)),
            page_of(&[e2.clone(), e3.clone()], Some(&e3)),
            page_of(std::slice::from_ref(&e4), None),
        ],
    );
    assert_no_cut("the limit 2", &answers, 2);
    // The first, whole.
    assert_json(
        "the limit 2, the first answer",
        &answers[0],
        &runs_of(&[S_XR, S_Q1], Some(&q1)),
    );

    // The limit 3: the last answer has three runs and no `next`.
    let answers = started.walk(CAROL, r#"{"limit":3}"#);
    assert_walk(
        "the limit 3",
        &answers,
        &[
            page_of(&[xr.clone(), q1.clone(), s1.clone()], Some(&s1)),
            page_of(&[pb.clone(), pa.clone(), e1.clone()], Some(&e1)),
            page_of(&[e2.clone(), e3.clone(), e4.clone()], None),
        ],
    );
    assert_no_cut("the limit 3", &answers, 3);

    // The limit 1: nine answers of one run each, the first eight with a `next` that is the
    // address of their run, the ninth without.
    let answers = started.walk(CAROL, r#"{"limit":1}"#);
    assert_eq!(answers.len(), 9);
    assert_walk("the limit 1", &answers, &full_pages(&nine(), 1));
    assert_no_cut("the limit 1", &answers, 1);
    assert_json(
        "the limit 1, the last answer",
        &answers[8],
        &runs_of(&[S_E4], None),
    );

    // The limit 8: eight runs and the next `E3`, then `E4`.
    let answers = started.walk(CAROL, r#"{"limit":8}"#);
    assert_walk(
        "the limit 8",
        &answers,
        &[
            page_of(&nine()[..8], Some(&e3)),
            page_of(std::slice::from_ref(&e4), None),
        ],
    );
    assert_no_cut("the limit 8", &answers, 8);

    // The limits 9 and 10: one answer of nine runs.
    for limit in [9, 10] {
        let answers = started.walk(CAROL, &format!(r#"{{"limit":{limit}}}"#));
        assert_walk(
            &format!("the limit {limit}"),
            &answers,
            &[page_of(&nine(), None)],
        );
        assert_json(
            &format!("the limit {limit}, whole"),
            &answers[0],
            &runs_of(&ALL_NINE, None),
        );
    }

    // With `active`: the finished runs between two answers bring no cut.
    let answers = started.walk(CAROL, r#"{"active":true,"limit":1}"#);
    assert_walk(
        "active, the limit 1",
        &answers,
        &[
            page_of(std::slice::from_ref(&xr), Some(&xr)),
            page_of(std::slice::from_ref(&q1), Some(&q1)),
            page_of(std::slice::from_ref(&s1), Some(&s1)),
            page_of(std::slice::from_ref(&e3), None),
        ],
    );
    assert_walk(
        "active, the limit 1, again",
        &answers,
        &full_pages(&unfinished(), 1),
    );
    assert_no_cut("active, the limit 1", &answers, 1);

    started.assert_unchanged();
}

/// A request of case 30: what it is, the status of its answer, and the call that sends it.
type Sent<'a> = (&'a str, u16, Box<dyn Fn() -> Answer + 'a>);

#[test]
fn case_30_run_list_has_no_error_of_its_own_and_changes_nothing() {
    // A seed without runs.
    let started = start(base());
    assert_exactly("BASE", &started.list(CAROL, "{}"), NO_RUNS);
    assert_exactly(
        "BASE, a workflow that has no run",
        &started.list(CAROL, r#"{"space":"team","workflow":"portal-export"}"#),
        NO_RUNS,
    );
    started.assert_unchanged();

    // A workflow that the seed does not know.
    let started = start(runs());
    assert_exactly(
        "RUNS, a workflow that the seed does not know",
        &started.list(CAROL, r#"{"space":"system","workflow":"ghost"}"#),
        NO_RUNS,
    );
    started.assert_unchanged();

    // A scope in which every address is unusable.
    let started = start(
        Listed::without_runs(hist())
            .unusable_run(&item(0))
            .unusable_run(&item(1)),
    );
    assert_exactly(
        "two unusable addresses",
        &started.list(ALICE, "{}"),
        NO_RUNS,
    );
    assert_exactly(
        "two unusable addresses, with a scope and the limit 1",
        &started.list(
            ALICE,
            r#"{"space":"team","workflow":"portal-export","limit":1}"#,
        ),
        NO_RUNS,
    );
    started.assert_unchanged();

    // Read-only: after each answer, a success or an error, the state is the seed.
    let started = start(runs_u());
    let incomplete = r#"{"space":"team","workflow":"portal-export"}"#;
    let requests: [Sent<'_>; 7] = [
        (
            "a list",
            200,
            Box::new(|| started.list(CAROL, r#"{"active":true,"limit":1}"#)),
        ),
        (
            "a list of a space that the caller does not see",
            404,
            Box::new(|| started.list(ALICE, r#"{"space":"sandbox"}"#)),
        ),
        ("a show", 200, Box::new(|| started.show(ALICE, &xr()))),
        (
            "a show of an address without a run",
            404,
            Box::new(|| started.show(ALICE, &none())),
        ),
        (
            "a show in a space that the caller does not see",
            404,
            Box::new(|| started.show(ALICE, &q1())),
        ),
        (
            "a show by a user id that the seed does not have",
            401,
            Box::new(|| started.show(NOBODY, &pa())),
        ),
        (
            "a show with a request that does not read",
            400,
            Box::new(|| started.call(ALICE, "run_show", incomplete)),
        ),
    ];
    for (what, status, send) in &requests {
        let answer = send();
        assert_eq!(answer.0, *status, "{what}: {}", show(&answer));
        assert!(
            started.snapshot() == runs_u().seed,
            "{what} changed the state of the stub"
        );
    }
    started.assert_unchanged();
}

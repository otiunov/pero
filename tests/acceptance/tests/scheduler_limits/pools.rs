//! Section 4 of the test cases, direct cases: pools. The cases 12 to 22, and the case 87 of
//! section 11.5, which is a direct case on the same spaces.

use std::pin::pin;

use pero_engine::Gate;

use crate::own::{
    load, loads, open_gate, pending, pool, pool_load, pools_of, ready, run, spaces_s, wf,
};
use crate::support::key;

/// Case 12: the limit of a pool.
#[tokio::test(flavor = "local")]
async fn case_12_the_limit_of_a_pool() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, r3) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
    );
    let (step, db) = (key("s"), pool("db"));

    let mut first = pin!(limits.step(&r1, &step, Some(&db)));
    let mut second = pin!(limits.step(&r2, &step, Some(&db)));
    let mut third = pin!(limits.step(&r3, &step, Some(&db)));
    let _first = ready("the first step of db", first.as_mut());
    let _second = ready("the second step of db", second.as_mut());
    pending("the third step of db", third.as_mut());

    assert_eq!(pool_load(&limits, "prod", "db"), load(2, 2, 1));
    assert_eq!(limits.steps(), load(8, 2, 1));
}

/// Case 13: a request that waits for its pool takes no place of the global limit.
#[tokio::test(flavor = "local")]
async fn case_13_a_request_that_waits_for_its_pool_takes_no_global_place() {
    let s = spaces_s();
    let limits = open_gate(3, &s.spaces);
    let (ra, rb, rc, rd, re) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
        run("prod", "d", 4),
        run("prod", "e", 5),
    );
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut a = pin!(limits.step(&ra, &step, Some(&heavy)));
    let mut b = pin!(limits.step(&rb, &step, Some(&heavy)));
    let mut c = pin!(limits.step(&rc, &step, None));
    let mut d = pin!(limits.step(&rd, &step, None));
    let mut e = pin!(limits.step(&re, &step, None));
    let _a = ready("A (heavy)", a.as_mut());
    pending("B (heavy)", b.as_mut());
    let _c = ready("C", c.as_mut());
    let _d = ready("D", d.as_mut());
    pending("E", e.as_mut());

    assert_eq!(limits.steps(), load(3, 3, 2));
    assert_eq!(pool_load(&limits, "prod", "heavy"), load(1, 1, 1));
}

/// Case 14: an earlier request of the pool goes first when the pool frees.
#[tokio::test(flavor = "local")]
async fn case_14_an_earlier_request_of_the_pool_goes_first() {
    let s = spaces_s();
    let limits = open_gate(2, &s.spaces);
    let (ra, rb, rc, rd) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
        run("prod", "d", 4),
    );
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut a = pin!(limits.step(&ra, &step, Some(&heavy)));
    let mut b = pin!(limits.step(&rb, &step, Some(&heavy)));
    let mut c = pin!(limits.step(&rc, &step, None));
    let mut d = pin!(limits.step(&rd, &step, None));
    let permit_a = ready("A (heavy)", a.as_mut());
    pending("B (heavy)", b.as_mut());
    let _c = ready("C", c.as_mut());
    pending("D", d.as_mut());

    drop(permit_a);
    pending("D after the drop of A", d.as_mut());
    let _b = ready("B after the drop of A", b.as_mut());
}

/// Case 15: a later request of the pool does not overtake.
#[tokio::test(flavor = "local")]
async fn case_15_a_later_request_of_the_pool_does_not_overtake() {
    let s = spaces_s();
    let limits = open_gate(2, &s.spaces);
    let (ra, rb, rc, rd) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
        run("prod", "d", 4),
    );
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut a = pin!(limits.step(&ra, &step, Some(&heavy)));
    let mut c = pin!(limits.step(&rc, &step, None));
    let mut d = pin!(limits.step(&rd, &step, None));
    let mut b = pin!(limits.step(&rb, &step, Some(&heavy)));
    let permit_a = ready("A (heavy)", a.as_mut());
    let permit_c = ready("C", c.as_mut());
    pending("D", d.as_mut());
    pending("B (heavy)", b.as_mut());

    drop(permit_a);
    pending("B after the drop of A", b.as_mut());
    let _d = ready("D after the drop of A", d.as_mut());
    assert_eq!(pool_load(&limits, "prod", "heavy"), load(1, 0, 1));

    drop(permit_c);
    let _b = ready("B after the drop of C", b.as_mut());
}

/// Case 16: a pool of the parent is shared with a child.
#[tokio::test(flavor = "local")]
async fn case_16_a_pool_of_the_parent_is_shared_with_a_child() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (of_prod, of_dev, of_dev_too) =
        (run("prod", "a", 1), run("dev", "a", 2), run("dev", "b", 3));
    let (step, db) = (key("s"), pool("db"));

    let mut first = pin!(limits.step(&of_prod, &step, Some(&db)));
    let mut second = pin!(limits.step(&of_dev, &step, Some(&db)));
    let mut third = pin!(limits.step(&of_dev_too, &step, Some(&db)));
    let permit_of_prod = ready("the step of prod", first.as_mut());
    let _of_dev = ready("the step of dev", second.as_mut());
    pending("the second step of dev", third.as_mut());

    assert_eq!(pool_load(&limits, "prod", "db"), load(2, 2, 1));
    assert_eq!(pool_load(&limits, "dev", "db"), load(2, 2, 1));

    drop(permit_of_prod);
    let _third = ready("the second step of dev, after the drop", third.as_mut());
}

/// Case 17: a child with a pool of its own under the same name.
#[tokio::test(flavor = "local")]
async fn case_17_a_child_with_a_pool_of_its_own_under_the_same_name() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (own1, own2, prod1, prod2) = (
        run("own", "a", 1),
        run("own", "b", 2),
        run("prod", "a", 3),
        run("prod", "b", 4),
    );
    let (step, db) = (key("s"), pool("db"));

    let mut first = pin!(limits.step(&own1, &step, Some(&db)));
    let mut second = pin!(limits.step(&own2, &step, Some(&db)));
    let mut third = pin!(limits.step(&prod1, &step, Some(&db)));
    let mut fourth = pin!(limits.step(&prod2, &step, Some(&db)));
    let _own1 = ready("the first step of own", first.as_mut());
    pending("the second step of own", second.as_mut());
    let _prod1 = ready("the first step of prod", third.as_mut());
    let _prod2 = ready("the second step of prod", fourth.as_mut());

    assert_eq!(pool_load(&limits, "own", "db"), load(1, 1, 1));
    assert_eq!(pool_load(&limits, "prod", "db"), load(2, 2, 0));
}

/// Case 18: a pool of the main file is one pool for every space.
#[tokio::test(flavor = "local")]
async fn case_18_a_pool_of_the_main_file_is_one_pool_for_every_space() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (of_solo, of_dev, of_own) = (run("solo", "a", 1), run("dev", "a", 2), run("own", "a", 3));
    let (step, shared) = (key("s"), pool("shared"));

    let mut first = pin!(limits.step(&of_solo, &step, Some(&shared)));
    let mut second = pin!(limits.step(&of_dev, &step, Some(&shared)));
    let mut third = pin!(limits.step(&of_own, &step, Some(&shared)));
    let _of_solo = ready("the step of solo", first.as_mut());
    let _of_dev = ready("the step of dev", second.as_mut());
    pending("the step of own", third.as_mut());

    for space in ["prod", "dev", "own", "solo"] {
        assert_eq!(
            pool_load(&limits, space, "shared"),
            load(2, 2, 1),
            "shared as {space} sees it"
        );
    }
}

/// Case 19: a child that overrides one name still shares the others.
#[tokio::test(flavor = "local")]
async fn case_19_a_child_that_overrides_one_name_still_shares_the_others() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (of_own, of_prod) = (run("own", "a", 1), run("prod", "a", 2));
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut first = pin!(limits.step(&of_own, &step, Some(&heavy)));
    let mut second = pin!(limits.step(&of_prod, &step, Some(&heavy)));
    let _of_own = ready("the step of own", first.as_mut());
    pending("the step of prod", second.as_mut());
}

/// Case 20: a pool that the space does not have.
#[tokio::test(flavor = "local")]
async fn case_20_a_pool_that_the_space_does_not_have() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (r1, r2) = (run("solo", "a", 1), run("solo", "b", 2));
    let (step, db) = (key("s"), pool("db"));

    let mut first = pin!(limits.step(&r1, &step, Some(&db)));
    let mut second = pin!(limits.step(&r2, &step, Some(&db)));
    let _first = ready("the first step of solo", first.as_mut());
    pending("the second step of solo", second.as_mut());

    assert_eq!(limits.steps(), load(1, 1, 1));
    assert_eq!(pool_load(&limits, "prod", "db"), load(2, 0, 0));
}

/// Case 21: a space that is not configured.
#[tokio::test(flavor = "local")]
async fn case_21_a_space_that_is_not_configured() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let ghost = run("ghost", "w", 1);
    let (one, step, db) = (wf(1), key("s"), pool("db"));

    let mut run_request = pin!(limits.run(&ghost, &one));
    let _run = ready("Gate::run of ghost", run_request.as_mut());
    let mut step_request = pin!(limits.step(&ghost, &step, Some(&db)));
    let _step = ready("Gate::step of ghost with db", step_request.as_mut());
    let mut again = pin!(limits.step_again(&ghost, &step, Some(&db)));
    let _again = ready("step_again of ghost with db", again.as_mut());

    assert_eq!(limits.steps(), load(8, 2, 0));
    assert_eq!(pools_of(&limits, "ghost"), loads(&[]));
    assert_eq!(pool_load(&limits, "prod", "db"), load(2, 0, 0));
}

/// Case 22: both places are freed together.
#[tokio::test(flavor = "local")]
async fn case_22_both_places_are_freed_together() {
    let s = spaces_s();
    let limits = open_gate(1, &s.spaces);
    let (ra, rb) = (run("prod", "a", 1), run("prod", "b", 2));
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut a = pin!(limits.step(&ra, &step, Some(&heavy)));
    let mut b = pin!(limits.step(&rb, &step, Some(&heavy)));
    let permit_a = ready("A (heavy)", a.as_mut());
    pending("B (heavy)", b.as_mut());

    drop(permit_a);
    assert_eq!(limits.steps(), load(1, 1, 0), "after the drop of A");
    assert_eq!(pool_load(&limits, "prod", "heavy"), load(1, 1, 0));
    let _b = ready("B", b.as_mut());
}

/// Case 87: a served request of a pool that is dropped before its next poll.
#[tokio::test(flavor = "local")]
async fn case_87_a_served_request_of_a_pool_that_is_dropped() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (ra, rb, rc) = (
        run("prod", "a", 1),
        run("prod", "b", 2),
        run("prod", "c", 3),
    );
    let (step, heavy) = (key("s"), pool("heavy"));

    let mut a = pin!(limits.step(&ra, &step, Some(&heavy)));
    let mut b = Box::pin(limits.step(&rb, &step, Some(&heavy)));
    let mut c = pin!(limits.step(&rc, &step, Some(&heavy)));
    let permit_a = ready("A (heavy)", a.as_mut());
    pending("B (heavy)", b.as_mut());
    pending("C (heavy)", c.as_mut());
    assert_eq!(pool_load(&limits, "prod", "heavy"), load(1, 1, 2));

    drop(permit_a);
    assert_eq!(
        pool_load(&limits, "prod", "heavy"),
        load(1, 1, 1),
        "after the drop of the permit of A, B being served"
    );

    drop(b);
    assert_eq!(
        pool_load(&limits, "prod", "heavy"),
        load(1, 1, 0),
        "after the drop of the future of B, C being served"
    );
    assert_eq!(limits.steps(), load(8, 1, 0));
    let _c = ready("C", c.as_mut());
}

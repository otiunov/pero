//! Cases 53 to 58: the effective settings (specification, E1 to E8 and G3).

use pero_contracts::workflow::{
    DEFAULT_GRACE, Hook, NotifyMode, OnOverlap, Retries, Step, StepSettings, WORKFLOW_FORMAT,
};
use pero_contracts::{Duration, FormatVersion};

use crate::support::{EXAMPLE, MIN, hook, nz, read, secs, settings, step_id, t};

#[test]
fn case_53_the_smallest_workflow_has_the_built_in_defaults() {
    let w = read(MIN);

    assert_eq!(w.max_runs(), nz(1));
    assert_eq!(w.on_overlap(), OnOverlap::Skip);
    assert_eq!(w.notify_mode(), NotifyMode::Extend);
    assert_eq!(
        w.step_settings(&w.steps[0]),
        settings(None, 1, 0, 1, 60, false)
    );

    assert_eq!(WORKFLOW_FORMAT, FormatVersion::V1);
    assert_eq!(WORKFLOW_FORMAT.get(), 1);
    assert_eq!(DEFAULT_GRACE, secs(60));
}

#[test]
fn case_54_the_example_resolves_each_setting_from_the_step_then_the_defaults() {
    let w = read(EXAMPLE);

    let expected = [
        ("fetch", settings(Some(secs(600)), 3, 30, 2, 60, false)),
        ("decide", settings(Some(secs(60)), 3, 30, 2, 60, false)),
        ("scrape", settings(Some(secs(1800)), 1, 30, 2, 120, false)),
        ("publish", settings(Some(secs(600)), 3, 30, 2, 60, false)),
    ];
    assert_eq!(w.steps.len(), expected.len());
    for (step, (id, settings)) in w.steps.iter().zip(expected) {
        assert_eq!(step.id, step_id(id));
        assert_eq!(w.step_settings(step), settings, "{id}");
    }

    let notify = w.notify.as_ref().unwrap();
    assert_eq!(w.hook_timeout(&w.on_success[0]), Some(secs(600)));
    assert_eq!(w.hook_timeout(&w.on_failure[0]), Some(secs(600)));
    assert_eq!(w.hook_timeout(&w.always[0]), Some(secs(300)));
    assert_eq!(w.hook_timeout(&notify.failed[0]), Some(secs(600)));
    assert_eq!(w.hook_timeout(&notify.recovered[0]), Some(secs(600)));

    assert_eq!(w.max_runs(), nz(1));
    assert_eq!(w.on_overlap(), OnOverlap::Skip);
    assert_eq!(w.notify_mode(), NotifyMode::Extend);
    assert!(w.schedule.as_ref().unwrap().is_enabled());
}

#[test]
fn case_55_step_settings_resolve_field_by_field_and_a_set_value_wins() {
    let x = read(
        "{format: 1, name: w, defaults: {retries: {delay: 10s}}, steps: [{id: a, run: echo, retries: {backoff: 3}, safe_to_restart: true, grace: 0s}, {id: b, run: echo, retries: {attempts: 5, delay: 0s}}, {id: c, run: echo, timeout: 0s}]}",
    );
    assert_eq!(x.steps.len(), 3);
    assert_eq!(
        x.step_settings(&x.steps[0]),
        settings(None, 1, 10, 3, 0, true)
    );
    assert_eq!(
        x.step_settings(&x.steps[1]),
        settings(None, 5, 0, 1, 60, false)
    );
    assert_eq!(
        x.step_settings(&x.steps[2]),
        settings(Some(Duration::ZERO), 1, 10, 1, 60, false)
    );

    let y = read(
        "{format: 1, name: w, defaults: {timeout: 10m, retries: {attempts: 3, delay: 30s, backoff: 2}}, steps: [{id: a, run: echo, retries: {}}, {id: b, run: echo, timeout: 1m, retries: {attempts: 1, delay: 0s, backoff: 1}}]}",
    );
    assert_eq!(y.steps.len(), 2);
    assert_eq!(
        y.step_settings(&y.steps[0]),
        settings(Some(secs(600)), 3, 30, 2, 60, false)
    );
    assert_eq!(
        y.step_settings(&y.steps[1]),
        settings(Some(secs(60)), 1, 0, 1, 60, false)
    );
}

#[test]
fn case_56_the_settings_of_the_workflow_fall_back_to_the_built_in_defaults() {
    let one = read(&t(&[
        "concurrency: {max_runs: 4, on_overlap: queue}",
        "notify: {mode: replace}",
        "schedule: {cron: x, enabled: false}",
    ]));
    assert_eq!(one.max_runs(), nz(4));
    assert_eq!(one.on_overlap(), OnOverlap::Queue);
    assert_eq!(one.notify_mode(), NotifyMode::Replace);
    assert!(!one.schedule.as_ref().unwrap().is_enabled());

    let two = read(&t(&[
        "concurrency: {}",
        "notify: {}",
        "schedule: {cron: x}",
    ]));
    assert_eq!(two.max_runs(), nz(1));
    assert_eq!(two.on_overlap(), OnOverlap::Skip);
    assert_eq!(two.notify_mode(), NotifyMode::Extend);
    assert!(two.schedule.as_ref().unwrap().is_enabled());

    let three = read(&t(&[
        "concurrency: {max_runs: 2}",
        "schedule: {cron: x, enabled: true}",
    ]));
    assert_eq!(three.max_runs(), nz(2));
    assert_eq!(three.on_overlap(), OnOverlap::Skip);
    assert_eq!(three.notify_mode(), NotifyMode::Extend);
    assert!(three.schedule.as_ref().unwrap().is_enabled());

    let four = read(&t(&["concurrency: {on_overlap: queue}"]));
    assert_eq!(four.max_runs(), nz(1));
    assert_eq!(four.on_overlap(), OnOverlap::Queue);
    assert_eq!(four.notify_mode(), NotifyMode::Extend);
    assert_eq!(four.schedule, None);
}

#[test]
fn case_57_a_hook_timeout_is_its_own_then_the_default_then_none() {
    let plain = hook("x");
    let own = Hook {
        timeout: Some(secs(5)),
        ..hook("x")
    };
    let zero = Hook {
        timeout: Some(Duration::ZERO),
        ..hook("x")
    };

    let w = read(MIN);
    assert_eq!(w.hook_timeout(&plain), None);
    assert_eq!(w.hook_timeout(&own), Some(secs(5)));

    let d = read(&t(&["defaults: {timeout: 10m}"]));
    assert_eq!(d.hook_timeout(&plain), Some(secs(600)));
    assert_eq!(d.hook_timeout(&own), Some(secs(5)));
    assert_eq!(d.hook_timeout(&zero), Some(Duration::ZERO));
}

#[test]
fn case_58_step_settings_work_for_a_step_that_is_not_in_the_workflow() {
    let d = read(&t(&["defaults: {timeout: 10m}"]));
    let foreign = Step {
        id: step_id("other"),
        needs: Vec::new(),
        workdir: None,
        run: "x".to_string(),
        timeout: Some(secs(u64::MAX)),
        retries: Some(Retries {
            attempts: Some(nz(u32::MAX)),
            delay: Some(secs(u64::MAX)),
            backoff: Some(nz(u32::MAX)),
        }),
        grace: Some(secs(u64::MAX)),
        secrets: Vec::new(),
        pool: None,
        probe: None,
        check: None,
        safe_to_restart: Some(true),
    };

    assert_eq!(
        d.step_settings(&foreign),
        StepSettings {
            timeout: Some(secs(u64::MAX)),
            attempts: nz(u32::MAX),
            delay: secs(u64::MAX),
            backoff: nz(u32::MAX),
            grace: secs(u64::MAX),
            safe_to_restart: true,
        }
    );
}

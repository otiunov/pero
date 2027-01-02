//! Cases 6 to 12: the order of the checks, and the caller.

use std::rc::Rc;

use pero_access::{
    AccessError, AuthenticationError, Authenticator, AuthorizationError, Authorizer,
};
use pero_api::queries::RunQueries;
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, ErrorCode, RunListRequest, RunLogRequest, RunRef,
    RunShowRequest,
};
use pero_state::{HistoryStore, LogStore, RunStore};

use crate::support::{
    ALICE, BOB, CAROL, Check, DAVE, ListRequestExt, LogRequestExt, NOBODY, Recording, Records,
    Scene, Script, Users, YAML, ask, chain, clean, context, error_record, fetch, got, identity,
    items, join_error, list, log_of, ob, page, r, rr, show, space, state, told, value,
};
use pero_contracts::state::RunStatus;

/// What one command answered, without its success.
pub struct Outcome {
    pub command: &'static str,
    pub error: Option<ApiError>,
    pub records: Records,
}

impl Outcome {
    /// The command was refused with this code and this message.
    #[track_caller]
    fn refused(&self, label: &str, code: ErrorCode, message: &str) {
        match &self.error {
            Some(error) => {
                assert_eq!(
                    error.code, code,
                    "{label}, {}: {:?}",
                    self.command, error.message
                );
                assert_eq!(error.message, message, "{label}, {}", self.command);
            }
            None => panic!("{label}: {} is a success, and not {code}", self.command),
        }
    }

    /// No record was written.
    #[track_caller]
    fn silent(&self, label: &str) {
        assert!(
            self.records.is_empty(),
            "{label}, {}: records were written: {:?}",
            self.command,
            self.records
        );
    }
}

/// The three commands by one caller: the list of the space, or of every space without one,
/// `run_show` of the run and `run_log` of its step `fetch`.
#[track_caller]
pub fn three<S, N, Z>(
    v: &RunQueries<S, N, Z>,
    caller: &Caller,
    space_name: Option<&str>,
    run: &RunRef,
) -> Vec<Outcome>
where
    S: RunStore + HistoryStore + LogStore,
    N: Authenticator,
    Z: Authorizer,
{
    let list_request = match space_name {
        Some(name) => list().space(name),
        None => list(),
    };
    let listed = ask(v, caller, list_request);
    let shown = ask(v, caller, show(run));
    let logged = ask(v, caller, log_of(run, &fetch()));
    vec![
        Outcome {
            command: RunListRequest::NAME,
            error: listed.answer.err(),
            records: listed.records,
        },
        Outcome {
            command: RunShowRequest::NAME,
            error: shown.answer.err(),
            records: shown.records,
        },
        Outcome {
            command: RunLogRequest::NAME,
            error: logged.answer.err(),
            records: logged.records,
        },
    ]
}

#[test]
fn case_6_validate_comes_first() {
    for (who, caller) in [("NOBODY", NOBODY), ("ALICE", ALICE)] {
        let script = Rc::new(Script::new());
        let users = Rc::new(Users::new());
        let recording = Rc::new(Recording::admits(&[("team", AccessLevel::Reader)]));
        let v = RunQueries::new(Rc::clone(&script), Rc::clone(&users), Rc::clone(&recording));

        let bad_list = list().workflow("billing");
        let want = bad_list.validate().unwrap_err();
        assert_eq!(want.code, ErrorCode::BadRequest);
        let label = format!("{who}, the list of a workflow without a space");
        ask(&v, &caller, bad_list)
            .refused(&label, want.code, &want.message)
            .silent(&label);

        let after_alone = log_of(&r(0), &fetch()).after(0);
        let empty_search = log_of(&r(0), &fetch()).search("");
        for (what, bad_log) in [
            ("after without attempt", after_alone),
            ("an empty search", empty_search),
        ] {
            let want = bad_log.validate().unwrap_err();
            assert_eq!(want.code, ErrorCode::BadRequest);
            let label = format!("{who}, run_log with {what}");
            ask(&v, &caller, bad_log)
                .refused(&label, want.code, &want.message)
                .silent(&label);
        }

        assert_eq!(users.calls(), Vec::new(), "{who}: the authenticator");
        assert_eq!(recording.calls(), Vec::new(), "{who}: the authorizer");
        assert_eq!(script.calls(), Vec::new(), "{who}: the store");
    }
}

#[test]
fn case_7_a_user_id_without_a_user() {
    let script = Rc::new(Script::new());
    let v = value(&script);
    for outcome in three(&v, &NOBODY, None, &r(0)) {
        outcome.refused(
            "NOBODY",
            ErrorCode::Unauthenticated,
            "no user has the user id 1999",
        );
        outcome.silent("NOBODY");
    }
    assert_eq!(script.calls(), Vec::new());
}

/// The nine requests of case 8, each with the space that the caller does not see.
#[track_caller]
pub fn nine<S>(v: &RunQueries<S, Users, pero_access::AccessMap>) -> Vec<(&'static str, Outcome)>
where
    S: RunStore + HistoryStore + LogStore,
{
    let mut outcomes = Vec::new();
    for outcome in three(v, &DAVE, Some("team"), &r(0)) {
        outcomes.push(("team", outcome));
    }
    for outcome in three(v, &ALICE, Some("ops"), &ob(1)) {
        outcomes.push(("ops", outcome));
    }
    for outcome in three(
        v,
        &CAROL,
        Some("nowhere"),
        &rr("nowhere", "portal-export", 0),
    ) {
        outcomes.push(("nowhere", outcome));
    }
    outcomes
}

#[test]
fn case_8_a_space_that_the_caller_does_not_see() {
    let scene = Scene::both();
    let outcomes = nine(&scene.value());
    assert_eq!(outcomes.len(), 9);
    for (space_name, outcome) in outcomes {
        let label = format!("over the files, the space {space_name}");
        outcome.refused(
            &label,
            ErrorCode::NotFound,
            &format!("no space {space_name} is visible to the caller"),
        );
        outcome.silent(&label);
    }

    // The same nine requests make no call of a store.
    let script = Rc::new(Script::new());
    for (space_name, outcome) in nine(&value(&script)) {
        let label = format!("over the scripted store, the space {space_name}");
        outcome.refused(
            &label,
            ErrorCode::NotFound,
            &format!("no space {space_name} is visible to the caller"),
        );
        outcome.silent(&label);
    }
    assert_eq!(script.calls(), Vec::new());
}

#[test]
fn case_9_every_level_may_read() {
    let scene = Scene::both();
    let v = scene.value();
    let callers = [("BOB", BOB), ("ALICE", ALICE), ("CAROL", CAROL)];

    let lists: Vec<_> = callers
        .iter()
        .map(|(who, caller)| {
            let told = ask(&v, caller, list().space("team"));
            told.silent(&format!("{who}, the list of team"));
            told.success(&format!("{who}, the list of team"))
        })
        .collect();
    assert_eq!(lists[0], lists[1], "the lists of BOB and ALICE");
    assert_eq!(lists[0], lists[2], "the lists of BOB and CAROL");

    let views: Vec<_> = callers
        .iter()
        .map(|(who, caller)| {
            let told = ask(&v, caller, show(&r(0)));
            told.silent(&format!("{who}, run_show of r(0)"));
            told.success(&format!("{who}, run_show of r(0)"))
        })
        .collect();
    assert_eq!(views[0], views[1], "the views of BOB and ALICE");
    assert_eq!(views[0], views[2], "the views of BOB and CAROL");

    let logs: Vec<_> = callers
        .iter()
        .map(|(who, caller)| {
            let told = ask(&v, caller, log_of(&r(0), &fetch()));
            told.silent(&format!("{who}, run_log of fetch"));
            told.success(&format!("{who}, run_log of fetch"))
        })
        .collect();
    assert_eq!(logs[0], logs[1], "the logs of BOB and ALICE");
    assert_eq!(logs[0], logs[2], "the logs of BOB and CAROL");
}

#[test]
fn case_10_a_forbidden_of_the_authorizer_is_passed_on() {
    let script = Rc::new(Script::new());
    let recording = Rc::new(Recording::new(Err(AuthorizationError::Forbidden {
        space: space("team"),
        level: AccessLevel::Reader,
        needed: AccessLevel::Administrator,
    })));
    let v = RunQueries::new(Rc::clone(&script), Rc::new(Users::new()), recording);
    for outcome in three(&v, &ALICE, Some("team"), &r(0)) {
        let want = ApiError::from(AccessError::Forbidden {
            command: outcome.command,
            space: space("team"),
            level: AccessLevel::Reader,
            needed: AccessLevel::Administrator,
        });
        assert_eq!(want.code, ErrorCode::Forbidden);
        outcome.refused("a forbidden of the authorizer", want.code, &want.message);
        if outcome.command == "run_show" {
            outcome.refused(
                "a forbidden of the authorizer",
                ErrorCode::Forbidden,
                "run_show needs the level administrator in the space team, and the caller has the level reader",
            );
        }
        outcome.silent("a forbidden of the authorizer");
    }
    assert_eq!(script.calls(), Vec::new());
}

#[test]
fn case_11_a_lookup_that_fails_is_logged() {
    let script = Rc::new(Script::new());
    let users = Rc::new(Users::new());
    for _ in 0..3 {
        users.stage(AuthenticationError::LookupStopped {
            uid: 1001,
            source: None,
        });
    }
    let v = RunQueries::new(
        Rc::clone(&script),
        Rc::clone(&users),
        Rc::new(crate::support::map()),
    );
    let outcomes = three(&v, &ALICE, Some("team"), &r(0));
    let commands: Vec<&str> = outcomes.iter().map(|outcome| outcome.command).collect();
    assert_eq!(commands, ["run_list", "run_show", "run_log"]);
    for outcome in outcomes {
        outcome.refused(
            "a lookup that stopped",
            ErrorCode::Internal,
            "the lookup of the user id 1001 did not finish",
        );
        assert_eq!(
            outcome.records,
            vec![error_record(format!(
                "{} could not admit the caller: the lookup of the user id 1001 did not finish",
                outcome.command
            ))],
            "the records of {}",
            outcome.command
        );
    }
    assert_eq!(script.calls(), Vec::new());
}

#[tokio::test(flavor = "local")]
async fn case_11_a_lookup_that_fails_is_logged_with_its_cause_on_a_runtime() {
    let join = join_error().await;
    let cause = join.to_string();
    let error = AuthenticationError::LookupStopped {
        uid: 1001,
        source: Some(join),
    };
    let chain = chain(&error);
    let script = Rc::new(Script::new());
    let users = Rc::new(Users::new());
    users.stage(error);
    let v = RunQueries::new(Rc::clone(&script), users, Rc::new(crate::support::map()));

    let told = told(&v, &ALICE, show(&r(0))).await;
    told.refused(
        "a lookup that stopped with a cause",
        ErrorCode::Internal,
        "the lookup of the user id 1001 did not finish",
    );
    told.wrote(
        "a lookup that stopped with a cause",
        &[error_record(format!(
            "run_show could not admit the caller: {chain}"
        ))],
    );
    assert!(
        told.records[0].1.ends_with(&format!(": {cause}")),
        "the record does not end with the cause {cause:?}: {:?}",
        told.records[0].1
    );
    assert_eq!(script.calls(), Vec::new());
}

#[test]
fn case_12_one_admit_with_the_arguments_of_the_request() {
    let run = r(0);
    let script = Rc::new(
        Script::new()
            .list(Ok(page(Vec::new(), None)))
            .list(Ok(page(Vec::new(), None)))
            .state(Ok(Some(state(&run, RunStatus::Success))))
            .context(Ok(Some(context(&run, YAML))))
            .copy(Ok(YAML.to_vec()))
            .steps(Ok(Vec::new()))
            .state(Ok(Some(state(&run, RunStatus::Success))))
            .log(Ok(clean(got(1, items![e1@0], 45)))),
    );
    let users = Rc::new(Users::new());
    let recording = Rc::new(Recording::admits(&[("team", AccessLevel::Reader)]));
    let v = RunQueries::new(Rc::clone(&script), Rc::clone(&users), Rc::clone(&recording));

    let alice = identity("alice");
    let without_space: Check = (alice.clone(), None, AccessLevel::Reader);
    let in_team: Check = (alice, Some(space("team")), AccessLevel::Reader);
    let mut callers = Vec::new();
    let mut checks = Vec::new();

    ask(&v, &ALICE, list()).success("the list without a space");
    callers.push(ALICE);
    checks.push(without_space);
    assert_eq!(users.calls(), callers, "after the list without a space");
    assert_eq!(recording.calls(), checks, "after the list without a space");

    ask(&v, &ALICE, list().space("team")).success("the list of team");
    callers.push(ALICE);
    checks.push(in_team.clone());
    assert_eq!(users.calls(), callers, "after the list of team");
    assert_eq!(recording.calls(), checks, "after the list of team");

    ask(&v, &ALICE, show(&run)).success("run_show");
    callers.push(ALICE);
    checks.push(in_team.clone());
    assert_eq!(users.calls(), callers, "after run_show");
    assert_eq!(recording.calls(), checks, "after run_show");

    ask(&v, &ALICE, log_of(&run, &fetch())).success("run_log");
    callers.push(ALICE);
    checks.push(in_team);
    assert_eq!(users.calls(), callers, "after run_log");
    assert_eq!(recording.calls(), checks, "after run_log");

    script.spent("case 12");
}

//! Apply, the checks in front: the cases 53 to 59 (FR1 to FR5, GN4, CK1, ST1).
//!
//! In each case the store is `REC`, the provider counts and the clock is `COUNT`.
//! *Untouched* means: the calls are `[]`, `names` was not called, `now` was not called, and
//! the call changes nothing.

use std::collections::BTreeMap;

use pero_access::{Admitted, Identity, Scope};
use pero_contracts::api::{
    AccessLevel, ApiError, ApplyOutcome, Command, ErrorCode, WorkflowApplyRequest,
};
use pero_preflight::{Applied, ApplyError, TargetSpace, apply_workflow};

use crate::support::{
    Counting, FOLDER_TEXT, NO_CALLS, NOTYAML, NOVAR, Names, Rec, Scene, Tree, Y1, Y2, acc_apply,
    alice, api, assert_api, assert_outcome, caller, dev, err, h1, ok, request, rita, t, team, user,
};

/// The store, the provider and the clock of one action, with the state before it.
struct Watch<'a> {
    scene: &'a Scene,
    rec: Rec<'a>,
    names: Names,
    count: Counting,
    before: Tree,
    existed: bool,
}

impl<'a> Watch<'a> {
    fn new(scene: &'a Scene) -> Watch<'a> {
        Watch {
            scene,
            rec: scene.rec(),
            names: Names::none(),
            count: Counting::new(t(0)),
            before: scene.tmp.tree(),
            existed: scene.tmp.data_exists(),
        }
    }

    async fn apply(
        &self,
        caller: &Admitted,
        target: &TargetSpace,
        apply: WorkflowApplyRequest,
    ) -> Result<Applied, ApplyError> {
        apply_workflow(
            &self.rec,
            &self.names,
            &self.count.clock,
            caller,
            target,
            apply,
        )
        .await
    }

    /// *Untouched*.
    fn assert_untouched(&self, what: &str) {
        assert_eq!(self.rec.calls(), NO_CALLS, "{what}: the store calls");
        assert_eq!(self.names.calls(), 0, "{what}: names was not called");
        assert_eq!(self.count.nows(), 0, "{what}: now was not called");
        assert_eq!(
            self.scene.tmp.tree(),
            self.before,
            "{what}: the call changes nothing"
        );
        assert_eq!(
            self.scene.tmp.data_exists(),
            self.existed,
            "{what}: the call changes nothing"
        );
    }
}

const NOT_ADMITTED: &str =
    "workflow_apply was called for the space dev without an admission of the caller to it";
const OTHER_SPACE: &str =
    "workflow_apply was called for the space dev with the values of the space team";
const NOT_ABSOLUTE: &str =
    "the request of workflow_apply is not valid: the member source_root is not an absolute path";

#[tokio::test(flavor = "local")]
async fn case_53_a_folder_managed_space_is_answered_before_anything_is_looked_at() {
    for start in ["S0", "S1"] {
        let scene = Scene::new();
        if start == "S1" {
            scene.s1().await;
        }
        let folder = scene.tmp.dev_folder();
        let requests = [
            ("(a)", request(&dev(), Y1, None, None)),
            ("(b)", request(&dev(), NOTYAML, None, Some(9))),
        ];
        for (part, apply) in requests {
            let what = format!("from {start}, {part}");
            let watch = Watch::new(&scene);

            let error = err(watch.apply(&alice(), &folder, apply).await, &what);

            match &error {
                ApplyError::FolderManaged { space } => assert_eq!(*space, dev(), "{what}"),
                other => panic!("{what}: expected FolderManaged, got {other:?}"),
            }
            assert_api(&api(error), ErrorCode::Conflict, FOLDER_TEXT, &what);
            watch.assert_untouched(&what);
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_54_a_caller_without_the_level_of_the_command_in_the_space_is_not_admitted() {
    let scopes: [(&str, &[(&str, AccessLevel)]); 4] = [
        ("(a)", &[("dev", AccessLevel::Reader)]),
        ("(b)", &[("team", AccessLevel::Administrator)]),
        (
            "(c)",
            &[
                ("dev", AccessLevel::Reader),
                ("team", AccessLevel::Administrator),
            ],
        ),
        ("(d)", &[]),
    ];
    assert_eq!(
        <WorkflowApplyRequest as Command>::LEVEL,
        AccessLevel::Member,
        "the level of the command"
    );
    for (what, levels) in scopes {
        let scene = Scene::new();
        let watch = Watch::new(&scene);
        let admitted = caller("alice", levels);

        let error = err(
            watch
                .apply(&admitted, &scene.dev, request(&dev(), Y1, None, None))
                .await,
            what,
        );

        match &error {
            ApplyError::NotAdmitted { command, space } => {
                assert_eq!(*command, "workflow_apply", "{what}: command");
                assert_eq!(*space, dev(), "{what}: space");
            }
            other => panic!("{what}: expected NotAdmitted, got {other:?}"),
        }
        assert_api(&api(error), ErrorCode::Internal, NOT_ADMITTED, what);
        watch.assert_untouched(what);
    }
}

#[tokio::test(flavor = "local")]
async fn case_55_the_values_of_another_space_are_refused() {
    let scene = Scene::new();
    let watch = Watch::new(&scene);

    let error = err(
        watch
            .apply(&alice(), &scene.tmp.team(), request(&dev(), Y1, None, None))
            .await,
        "the apply",
    );

    match &error {
        ApplyError::OtherSpace {
            command,
            space,
            given,
        } => {
            assert_eq!(*command, "workflow_apply", "command");
            assert_eq!(*space, dev(), "space");
            assert_eq!(*given, team(), "given");
        }
        other => panic!("expected OtherSpace, got {other:?}"),
    }
    assert_api(&api(error), ErrorCode::Internal, OTHER_SPACE, "the apply");
    watch.assert_untouched("the apply");
}

#[tokio::test(flavor = "local")]
async fn case_56_a_source_root_that_is_no_absolute_path_is_a_bad_request() {
    for root in ["relative/root", ""] {
        let what = format!("the source root {root:?}");
        let scene = Scene::new();
        let watch = Watch::new(&scene);
        let apply = request(&dev(), Y1, Some(root), None);
        let Err(of_the_contract) = apply.validate() else {
            panic!("{what}: validate() of the request accepts it");
        };
        assert_api(
            &of_the_contract,
            ErrorCode::BadRequest,
            NOT_ABSOLUTE,
            &format!("{what}: the error of validate()"),
        );

        let error = err(watch.apply(&alice(), &scene.dev, apply).await, &what);

        match &error {
            ApplyError::Request(inner) => assert_eq!(
                *inner, of_the_contract,
                "{what}: the inner error is that of validate()"
            ),
            other => panic!("{what}: expected Request, got {other:?}"),
        }
        assert_eq!(
            ApiError::from(error),
            of_the_contract,
            "{what}: ApiError::from equals the error of validate()"
        );
        watch.assert_untouched(&what);
    }
}

#[tokio::test(flavor = "local")]
async fn case_57_the_checks_in_front_are_made_in_their_order() {
    let scene = Scene::new();
    let elsewhere = caller("elsewhere", &[("team", AccessLevel::Administrator)]);
    let alice = alice();
    let team_folder = scene.tmp.team_folder();
    let dev_folder = scene.tmp.dev_folder();

    // (1) Not admitted, the values of another space, no absolute root, a folder-managed
    // space and a text with a fault: the admission answers.
    let watch = Watch::new(&scene);
    let error = err(
        watch
            .apply(
                &elsewhere,
                &team_folder,
                request(&dev(), NOTYAML, Some("x"), None),
            )
            .await,
        "(1)",
    );
    assert!(
        matches!(error, ApplyError::NotAdmitted { .. }),
        "(1): expected NotAdmitted, got {error:?}"
    );
    assert_eq!(error.code(), ErrorCode::Internal, "(1): the code");
    assert_eq!(api(error).code, ErrorCode::Internal, "(1): the code of api");

    // (2) Admitted: the space answers.
    let error = err(
        watch
            .apply(
                &alice,
                &team_folder,
                request(&dev(), NOTYAML, Some("x"), None),
            )
            .await,
        "(2)",
    );
    assert!(
        matches!(error, ApplyError::OtherSpace { .. }),
        "(2): expected OtherSpace, got {error:?}"
    );
    assert_eq!(error.code(), ErrorCode::Internal, "(2): the code");

    // (3) The values of the space of the request: the rule of the request answers.
    let error = err(
        watch
            .apply(
                &alice,
                &dev_folder,
                request(&dev(), NOTYAML, Some("x"), None),
            )
            .await,
        "(3)",
    );
    assert!(
        matches!(error, ApplyError::Request(_)),
        "(3): expected Request, got {error:?}"
    );
    assert_eq!(error.code(), ErrorCode::BadRequest, "(3): the code");

    // (4) An absolute root: the management mode answers.
    let error = err(
        watch
            .apply(
                &alice,
                &dev_folder,
                request(&dev(), NOTYAML, Some("/x"), Some(9)),
            )
            .await,
        "(4)",
    );
    assert!(
        matches!(error, ApplyError::FolderManaged { .. }),
        "(4): expected FolderManaged, got {error:?}"
    );
    assert_eq!(error.code(), ErrorCode::Conflict, "(4): the code");
    watch.assert_untouched("(1) to (4)");

    // (5) An API-managed space: the check answers, before the base version.
    let error = err(
        watch
            .apply(
                &alice,
                &scene.dev,
                request(&dev(), NOTYAML, Some("/x"), Some(9)),
            )
            .await,
        "(5)",
    );
    assert!(
        matches!(error, ApplyError::Refused { .. }),
        "(5): expected Refused, got {error:?}"
    );
    assert_eq!(error.code(), ErrorCode::Invalid, "(5): the code");
    assert_eq!(watch.rec.calls(), NO_CALLS, "(5): the store calls");
}

#[tokio::test(flavor = "local")]
async fn case_58_of_the_caller_only_the_actor_is_used() {
    let scene = Scene::new();
    let admitted = Admitted {
        identity: Identity::new("alice", ["ops", "staff"]),
        scope: Scope::new(BTreeMap::from([(dev(), AccessLevel::Member)])),
    };

    scene.at(0);
    let applied = ok(scene.apply(&admitted, Y1, None, None).await, "the apply");

    assert_eq!(
        applied.response.accepted.accepted_by,
        user("alice"),
        "accepted.accepted_by"
    );
    assert_eq!(
        scene.trail().await,
        [acc_apply(1, h1(), t(0), "alice")],
        "the audit record names the same actor"
    );
}

#[tokio::test(flavor = "local")]
async fn case_59_the_clock_is_read_once_in_a_call_that_reaches_its_store_calls() {
    let scene = Scene::new();
    let names = Names::none();
    let count = Counting::new(t(0));
    let alice = alice();
    let rita = rita();
    let dev_folder = scene.tmp.dev_folder();
    let team_space = scene.tmp.team();

    // Each action with what it must answer, so that a count is not read off another call
    // than the one that the case means.
    let actions: [(
        &str,
        &Admitted,
        &TargetSpace,
        WorkflowApplyRequest,
        u32,
        usize,
    ); 9] = [
        (
            "apply(rita, Y1, -, -)",
            &rita,
            &scene.dev,
            request(&dev(), Y1, None, None),
            0,
            0,
        ),
        (
            "the call of case 55",
            &alice,
            &team_space,
            request(&dev(), Y1, None, None),
            0,
            0,
        ),
        (
            "apply(alice, Y1, Some(\"x\"), -)",
            &alice,
            &scene.dev,
            request(&dev(), Y1, Some("x"), None),
            0,
            0,
        ),
        (
            "the call of case 53 (a)",
            &alice,
            &dev_folder,
            request(&dev(), Y1, None, None),
            0,
            0,
        ),
        (
            "apply(alice, NOVAR, -, -)",
            &alice,
            &scene.dev,
            request(&dev(), NOVAR, None, None),
            0,
            1,
        ),
        (
            "apply(alice, Y1, -, Some(1))",
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, Some(1)),
            1,
            1,
        ),
        (
            "apply(alice, Y1, -, -)",
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, None),
            1,
            1,
        ),
        (
            "the same again",
            &alice,
            &scene.dev,
            request(&dev(), Y1, None, None),
            1,
            1,
        ),
        (
            "apply(alice, Y2, -, Some(1))",
            &alice,
            &scene.dev,
            request(&dev(), Y2, None, Some(1)),
            1,
            1,
        ),
    ];
    let mut answers = Vec::new();
    for (what, admitted, target, apply, nows, asked) in actions {
        let nows_before = count.nows();
        let asked_before = names.calls();

        let answer =
            apply_workflow(&scene.store, &names, &count.clock, admitted, target, apply).await;

        assert_eq!(
            count.nows() - nows_before,
            nows,
            "{what}: the calls of now during the call, which answered {answer:?}"
        );
        assert_eq!(
            names.calls() - asked_before,
            asked,
            "{what}: the calls of names during the call, which answered {answer:?}"
        );
        answers.push(answer);
    }

    // The nine answers are those that the case means. A sleep would have failed the case:
    // `sleep_until` and `sleep` of `COUNT` panic.
    let mut answers = answers.into_iter();
    let mut next = |what: &str| match answers.next() {
        Some(answer) => answer,
        None => panic!("{what}: the case has no such answer"),
    };
    assert!(
        matches!(next("1"), Err(ApplyError::NotAdmitted { .. })),
        "the first"
    );
    assert!(
        matches!(next("2"), Err(ApplyError::OtherSpace { .. })),
        "the second"
    );
    assert!(
        matches!(next("3"), Err(ApplyError::Request(_))),
        "the third"
    );
    assert!(
        matches!(next("4"), Err(ApplyError::FolderManaged { .. })),
        "the fourth"
    );
    assert!(
        matches!(next("5"), Err(ApplyError::Refused { .. })),
        "the fifth"
    );
    assert!(matches!(next("6"), Err(ApplyError::Store(_))), "the sixth");
    assert_outcome(
        &ok(next("7"), "the seventh"),
        ApplyOutcome::Created,
        1,
        "the seventh",
    );
    assert_outcome(
        &ok(next("8"), "the eighth"),
        ApplyOutcome::Unchanged,
        1,
        "the eighth",
    );
    assert_outcome(
        &ok(next("9"), "the ninth"),
        ApplyOutcome::Replaced,
        2,
        "the ninth",
    );
}

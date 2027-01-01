//! A definition that does not pass the preflight check is not written: the cases 56 to 59
//! (specification, section 6.3, E9, E11 and E12, and the decisions D4, D8, D13, D16, D18
//! and D19). The store is a `pero_state::FileStore` over `TMP/data`; the check is a closure
//! of the test or the real `pero_preflight::check_file`. No process is started.

use std::cell::{Cell, RefCell};

use pero_contracts::api::{CheckFinding, CheckLayer, CheckReport};
use pero_ops::{ensure_built_in, system_notify};

use crate::support::{
    BOTH, FILE_AND_ENVIRONMENT, NO_CHAT_TOKEN, REFUSED_MESSAGE, TEXT, Tmp, assert_empty, chat,
    copy_of, created, ensure, env, envn, exists, make_folder, ops, pass, prune, prune_step, real,
    refused, report, report_of, sys, t1, t2, tell,
};

#[tokio::test(flavor = "local")]
async fn case_56_a_report_with_a_finding_refuses_the_definition() {
    let tmp = Tmp::new();
    assert_empty(&tmp);
    let store = tmp.store();
    let finding = CheckFinding {
        layer: CheckLayer::Environment,
        step: None,
        message: "the space system has no variable PERO_EXE".to_owned(),
    };
    let returned = report_of(&FILE_AND_ENVIRONMENT, &[finding]);
    // The check keeps the bytes of every call.
    let seen: RefCell<Vec<Vec<u8>>> = RefCell::new(Vec::new());
    let check = |bytes: &[u8]| -> CheckReport {
        seen.borrow_mut().push(bytes.to_vec());
        returned.clone()
    };

    let answer = ensure(&store, TEXT, t1(), check).await;

    let message = match &answer {
        Err(error) => error.to_string(),
        Ok(ensured) => panic!("expected Err(Refused), got Ok({ensured:?})"),
    };
    let found = refused(answer, &sys(), &prune());
    assert_eq!(found, returned);
    assert_eq!(*seen.borrow(), [TEXT.as_bytes().to_vec()]);
    assert_empty(&tmp);
    assert_eq!(copy_of(&store, &sys(), &prune()).await, None);
    assert_empty(&tmp);
    assert_eq!(message, REFUSED_MESSAGE);
}

#[tokio::test(flavor = "local")]
async fn case_57_only_a_report_of_both_layers_passes() {
    use CheckLayer::{Environment, File, Probe};

    let refusing: [(&str, &[CheckLayer]); 4] = [
        ("a", &[]),
        ("b", &[File]),
        ("c", &[Environment]),
        ("d", &[File, Probe]),
    ];
    for (part, layers) in refusing {
        let tmp = Tmp::new();
        assert_empty(&tmp);
        let store = tmp.store();
        let calls = Cell::new(0);

        let answer = ensure(&store, TEXT, t1(), report(layers, &[], &calls)).await;

        let found = match answer {
            Err(_) => refused(answer, &sys(), &prune()),
            Ok(ensured) => panic!("({part}) expected Err(Refused), got Ok({ensured:?})"),
        };
        assert_eq!(found, report_of(layers, &[]), "({part})");
        assert_eq!(calls.get(), 1, "({part}) the calls of the check");
        assert_empty(&tmp);
    }

    let passing: [(&str, &[CheckLayer]); 2] = [
        ("e", &[File, Environment, Probe]),
        ("f", &[Environment, File]),
    ];
    for (part, layers) in passing {
        let tmp = Tmp::new();
        assert_empty(&tmp);
        let store = tmp.store();
        let calls = Cell::new(0);

        let answer = ensure(&store, TEXT, t1(), report(layers, &[], &calls)).await;

        let accepted = match answer {
            Ok(_) => created(answer).0,
            Err(error) => panic!("({part}) expected Ok(Created), got Err({error:?})"),
        };
        assert_eq!(accepted.version, 1, "({part})");
        assert_eq!(calls.get(), 1, "({part}) the calls of the check");
    }
}

#[tokio::test(flavor = "local")]
async fn case_58_the_real_check_decides_whether_the_definition_is_written() {
    // (a) An apps root at which nothing is; the next start tries again.
    {
        let tmp = Tmp::new();
        assert_empty(&tmp);
        let store = tmp.store();
        let none = tmp.at("none");
        let environment = env(&BOTH, &none);

        let found = refused(
            ensure(&store, TEXT, t1(), real(&environment)).await,
            &sys(),
            &prune(),
        );
        assert_eq!(found.layers, FILE_AND_ENVIRONMENT, "(a)");
        assert_eq!(found.findings.len(), 1, "(a) {:?}", found.findings);
        assert_eq!(found.findings[0].step, Some(prune_step()), "(a)");
        assert_empty(&tmp);

        make_folder(&none);
        let (accepted, _) = created(ensure(&store, TEXT, t2(), real(&environment)).await);
        assert_eq!(accepted.version, 1, "(a)");
        assert_eq!(accepted.accepted_at, t2(), "(a)");
    }

    // (b) A space without the two variables.
    {
        let tmp = Tmp::new();
        assert_empty(&tmp);
        let store = tmp.store();
        let environment = env(&[], &tmp.apps());

        let found = refused(
            ensure(&store, TEXT, t1(), real(&environment)).await,
            &sys(),
            &prune(),
        );
        assert_eq!(found.findings.len(), 2, "(b) {:?}", found.findings);
        for finding in &found.findings {
            assert_eq!(finding.step, None, "(b) {finding:?}");
        }
        assert_empty(&tmp);
    }

    // (c) A default notification that names a secret, and the list that the system space
    // takes in its place.
    {
        let tmp = Tmp::new();
        assert_empty(&tmp);
        let store = tmp.store();
        let (apps, bin) = (tmp.apps(), tmp.bin());
        let list = [tell(), chat()];
        let environment = envn(&apps, &list, &[], &bin);

        let found = refused(
            ensure(&store, TEXT, t1(), real(&environment)).await,
            &sys(),
            &prune(),
        );
        assert_eq!(found.findings.len(), 1, "(c) {:?}", found.findings);
        assert_eq!(found.findings[0].message, NO_CHAT_TOKEN, "(c)");
        assert_empty(&tmp);

        let commands = system_notify(&list).commands;
        let environment = envn(&apps, &commands, &[], &bin);
        let (accepted, _) = created(ensure(&store, TEXT, t1(), real(&environment)).await);
        assert_eq!(accepted.version, 1, "(c)");
    }
}

#[tokio::test(flavor = "local")]
async fn case_59_the_function_does_not_read_the_text_itself() {
    const NOT: &str = "not a workflow\n";

    let tmp = Tmp::new();
    assert_empty(&tmp);
    let store = tmp.store();
    let environment = env(&BOTH, &tmp.apps());

    // (a)
    let answer = ensure_built_in(&store, &ops(), &prune(), NOT, t1(), real(&environment)).await;
    let found = refused(answer, &ops(), &prune());
    assert_eq!(found.layers, [CheckLayer::File], "(a)");
    assert!(!found.findings.is_empty(), "(a)");
    for finding in &found.findings {
        assert_eq!(finding.layer, CheckLayer::File, "(a) {finding:?}");
    }
    assert_empty(&tmp);

    // (b)
    let calls = Cell::new(0);
    let answer = ensure_built_in(&store, &ops(), &prune(), NOT, t1(), pass(NOT, &calls)).await;
    let (accepted, _) = created(answer);
    assert_eq!(accepted.version, 1, "(b)");
    match copy_of(&store, &ops(), &prune()).await {
        Some(copy) => assert_eq!(copy.yaml.as_bytes(), NOT.as_bytes(), "(b)"),
        None => panic!("(b) the store has no workflow prune of the space ops"),
    }
    assert!(
        !exists(&format!("{}/workflows/system", tmp.root())),
        "(b) something is at the folder of the space system"
    );
}

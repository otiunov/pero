//! Helpers shared by the test modules of this task: the documents of the specification,
//! section 6.1, the short forms of the texts of the test cases, and the two checks that the
//! conventions of the test cases ask for on every file and on every fault.

use std::error::Error;

use pero_contracts::api::CheckLayer;
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{ParamName, SecretName, VarName, Workflow};
use pero_contracts::{ContentHash, StepId};
use pero_workflow::{FileCheck, FileError, ValidationError, check_bytes, parse, validate};

/// `HELLO` of the specification, section 6.1: the file of the skeleton.
pub const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

/// The hash of `HELLO` (specification, section 6.1).
pub const HELLO_HASH: &str =
    "sha256:302c93dac5d8c33a7541589b049765967c7cf9e512d03856478ee77fcd144322";

/// `FULL` of the specification, section 6.1: the `EXAMPLE` of 011 without its `schedule`
/// block (design review 1, finding 3). It ends with one line break.
pub const FULL: &str = r#"format: 1
name: portal-export
description: Daily data export from the portal
vars: [PORTAL_API_URL]

params:
  full_refresh:
    type: bool
    default: false
    description: Reload all data
  region:
    type: choice
    choices: [eu, us]
    default: eu

concurrency:
  max_runs: 1
  on_overlap: skip

defaults:
  timeout: 10m
  retries:
    attempts: 3
    delay: 30s
    backoff: 2

steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json

  - id: decide
    needs: [fetch]
    workdir: tasks/portal
    run: uv run decide.py
    timeout: 1m

  - id: scrape
    needs: [decide]
    workdir: tasks/agent
    run: npx scrape-agent
    timeout: 30m
    retries:
      attempts: 1
    grace: 2m
    pool: browsers
    safe_to_restart: false

  - id: publish
    needs: [scrape]
    workdir: ./publish
    run: uv run publish.py --region $PERO_PARAM_REGION

on_success:
  - run: ./archive_files.sh
on_failure:
  - run: ./quarantine_files.sh
always:
  - run: ./cleanup.sh
    timeout: 5m

notify:
  mode: extend
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
    - run: ./start_investigation_agent.sh
  recovered:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
"#;

/// `ORDER` of the specification, section 6.1: a fault of almost every kind. The escapes `\0`
/// are written as in the file, inside the double quotes of YAML.
pub const ORDER: &str = r#"format: 1
name: w
vars: [B, A, B, A]
params:
  zone:
    type: choice
    choices: [eu, eu]
    default: us
  count:
    type: number
    default: many
    choices: [1]
defaults:
  timeout: 0s
steps:
  - id: b
    needs: [a, nope, b, a]
    workdir: "w\0"
    run: " "
    timeout: 0s
    secrets: [S, T, S]
    probe: ""
    check:
      file: "f\0"
      schema: "\0"
  - id: a
    needs: [b]
    run: echo
  - id: a
    run: "\0"
    timeout: 0s
on_success:
  - run: ""
    workdir: "\0"
    secrets: [K, K]
on_failure:
  - run: x
    timeout: 0s
always:
  - run: "\0"
notify:
  failed:
    - run: " "
  recovered:
    - run: x
      secrets: [R, R]
"#;

/// `F(top, extra)` of the specification: `top` holds whole lines of the workflow, `extra` whole
/// lines of the step `a` and after them whole lines of the workflow.
pub fn f(top: &str, extra: &str) -> String {
    format!("format: 1\nname: w\n{top}steps:\n  - id: a\n    run: echo\n    timeout: 1m\n{extra}")
}

/// `S(step)` of the specification: one step, written as a flow mapping.
pub fn s(step: &str) -> String {
    format!("format: 1\nname: w\nsteps:\n  - {step}\n")
}

/// The start of `G` and of `MANY`.
const WITH_DEFAULT: &str = "format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n";

/// `G(items)` of the specification. The item `id` is a step without needs, and the item
/// `id: n1 n2` a step that needs `n1` and `n2`.
pub fn g<T: AsRef<str>>(items: &[T]) -> String {
    let mut file = String::from(WITH_DEFAULT);
    for item in items {
        match item.as_ref().split_once(": ") {
            None => file.push_str(&format!("  - {{id: {}, run: echo}}\n", item.as_ref())),
            Some((id, needs)) => {
                let needs: Vec<&str> = needs.split(' ').collect();
                file.push_str(&format!(
                    "  - {{id: {id}, run: echo, needs: [{}]}}\n",
                    needs.join(", ")
                ));
            }
        }
    }
    file
}

/// `P(def)` of the specification: one parameter `p`.
pub fn p(def: &str) -> String {
    f(&format!("params:\n  p: {def}\n"), "")
}

/// `MANY(n)` of the specification: the n steps `s0` to `s{n-1}`.
pub fn many(count: usize) -> String {
    let mut file = String::from(WITH_DEFAULT);
    for index in 0..count {
        file.push_str(&format!("  - {{id: s{index}, run: echo}}\n"));
    }
    file
}

/// The lines of one of the five lists with `count` commands `{run: x}`, as `LIST` of the
/// specification writes them. `list` is the path of the list in the file: `on_success`,
/// `on_failure`, `always`, `notify.failed` or `notify.recovered`.
pub fn list_lines(list: &str, count: usize) -> String {
    let (head, line) = match list {
        "on_success" | "on_failure" | "always" => (format!("{list}:\n"), "  - {run: x}\n"),
        "notify.failed" => ("notify:\n  failed:\n".to_string(), "    - {run: x}\n"),
        "notify.recovered" => ("notify:\n  recovered:\n".to_string(), "    - {run: x}\n"),
        other => panic!("{other:?} is not one of the five lists"),
    };
    format!("{head}{}", line.repeat(count))
}

/// `LIST(list, n)` of the specification.
pub fn list(list: &str, count: usize) -> String {
    format!("{}{}", f("", ""), list_lines(list, count))
}

/// The ring of 1,000 steps of the specification, section 6.3: `s{i}` needs `s{(i + 1) mod n}`.
pub fn ring(count: usize) -> String {
    let items: Vec<String> = (0..count)
        .map(|index| format!("s{index}: s{}", (index + 1) % count))
        .collect();
    g(&items)
}

/// `UNK(n)` of the test cases, section 11: a line of the step `a` with the n needs `x0` to
/// `x{n-1}`.
pub fn unk(count: usize) -> String {
    let names: Vec<String> = (0..count).map(|index| format!("x{index}")).collect();
    format!("    needs: [{}]\n", names.join(", "))
}

/// `VARS(n)` of the test cases, section 11: every name `V0` to `V{n-1}` twice.
pub fn vars(count: usize) -> String {
    let names: Vec<String> = (0..count)
        .map(|index| format!("V{index}, V{index}"))
        .collect();
    format!("vars: [{}]\n", names.join(", "))
}

/// A step id.
pub fn id(text: &str) -> StepId {
    match StepId::new(text) {
        Ok(id) => id,
        Err(error) => panic!("{text:?} is not a step id: {error}"),
    }
}

/// The key of a step.
pub fn key(text: &str) -> StepKey {
    StepKey::Step(id(text))
}

/// The key of the command at `index` of a list.
pub fn entry(list: CommandList, index: u32) -> StepKey {
    StepKey::Entry { list, index }
}

/// A parameter name.
pub fn param(text: &str) -> ParamName {
    match ParamName::new(text) {
        Ok(name) => name,
        Err(error) => panic!("{text:?} is not a parameter name: {error}"),
    }
}

/// A variable name.
pub fn var(text: &str) -> VarName {
    match VarName::new(text) {
        Ok(name) => name,
        Err(error) => panic!("{text:?} is not a variable name: {error}"),
    }
}

/// A secret name.
pub fn secret(text: &str) -> SecretName {
    match SecretName::new(text) {
        Ok(name) => name,
        Err(error) => panic!("{text:?} is not a secret name: {error}"),
    }
}

/// NT(k) of the test cases.
pub fn nt(key: &str) -> String {
    format!(
        "{key}: no timeout is set: set timeout here, or defaults.timeout for the whole workflow"
    )
}

/// ZT(k) of the test cases.
pub fn zt(key: &str) -> String {
    format!("{key}: timeout is 0s, and a timeout is at least 1s")
}

/// ZD of the test cases.
pub const ZD: &str = "defaults.timeout is 0s, and a timeout is at least 1s";

/// The text of `NoSteps`.
pub const NO_STEPS: &str = "the workflow has no steps";

/// BR(k) of the test cases.
pub fn br(key: &str) -> String {
    format!("{key}: run has no command: it is empty or holds only white space")
}

/// BP(k) of the test cases.
pub fn bp(key: &str) -> String {
    format!("{key}: probe has no command: it is empty or holds only white space")
}

/// NUL(k, f) of the test cases.
pub fn nul(key: &str, field: &str) -> String {
    format!(
        "{key}: {field} holds a NUL character (U+0000), which cannot be passed to the operating system"
    )
}

/// UN(k, n) of the test cases.
pub fn un(key: &str, need: &str) -> String {
    format!("{key}: needs names {need}, and the workflow has no step with that id")
}

/// SN(k) of the test cases.
pub fn sn(key: &str) -> String {
    format!("{key}: needs names the step itself")
}

/// DN(k, n) of the test cases.
pub fn dn(key: &str, need: &str) -> String {
    format!("{key}: needs names the step {need} more than once")
}

/// DS(k, n) of the test cases.
pub fn ds(key: &str, name: &str) -> String {
    format!("{key}: secrets names the secret {name} more than once")
}

/// DV(n) of the test cases.
pub fn dv(name: &str) -> String {
    format!("vars names the variable {name} more than once")
}

/// ID(i, c) of the test cases.
pub fn dup_id(id: &str, count: usize) -> String {
    format!("the step id {id} is used by {count} steps, and a step id is unique in a workflow")
}

/// CY(n, chain) of the test cases.
pub fn cy(count: usize, chain: &str) -> String {
    format!("the steps need each other in a cycle of {count} steps: {chain} (each needs the next)")
}

/// WT(found, type) of the test cases, for the parameter `name`.
pub fn wt_of(name: &str, found: &str, kind: &str) -> String {
    let hint = match kind {
        "string" | "choice" => ": put the value in quotes to make it a text",
        "bool" => ": a boolean is written true or false, without quotes",
        "number" => "",
        other => panic!("{other:?} is not a parameter type"),
    };
    format!("the default of the parameter {name} is {found}, and its type is {kind}{hint}")
}

/// WT(found, type) of the test cases.
pub fn wt(found: &str, kind: &str) -> String {
    wt_of("p", found, kind)
}

/// NC(q) of the test cases.
pub fn nc(quoted: &str) -> String {
    format!("the default of the parameter p is the text {quoted}, which is not one of its choices")
}

/// DC(q) of the test cases.
pub fn dc(quoted: &str) -> String {
    format!("the parameter p lists the choice {quoted} more than once")
}

/// CN(type) of the test cases.
pub fn cn(kind: &str) -> String {
    format!(
        "the parameter p has choices, and its type is {kind}: only a parameter of the type choice has choices"
    )
}

/// NOC of the test cases.
pub const NOC: &str = "the parameter p has the type choice and no choices";

/// ND(q) of the test cases.
pub fn nd(quoted: &str) -> String {
    format!(
        "the default of the parameter p is the text {quoted}, which holds a NUL character (U+0000) and cannot be passed to a step"
    )
}

/// NCH(q) of the test cases.
pub fn nch(quoted: &str) -> String {
    format!(
        "the parameter p lists the choice {quoted}, which holds a NUL character (U+0000) and cannot be passed to a step"
    )
}

/// TMS(n) of the test cases.
pub fn tms(count: usize) -> String {
    format!("the workflow has {count} steps, and a workflow has at most 1000")
}

/// TMC(l) of the test cases.
pub fn tmc(list: &str) -> String {
    format!("{list} has 101 commands, and a list of commands has at most 100")
}

/// TMF of the test cases.
pub const TMF: &str = "more than 100 faults were found, and only the first 100 are listed";

/// A short form of a file for the message of a failed assertion.
pub fn shown(file: &[u8]) -> String {
    let text = String::from_utf8_lossy(file);
    if text.chars().count() <= 600 {
        format!("{text:?}")
    } else {
        let start: String = text.chars().take(600).collect();
        format!("{start:?}... ({} bytes)", file.len())
    }
}

/// The key that the specification, section 4, gives a fault: the step of the four faults that
/// hold a step id, the key of the five that hold a key, and none for every other fault.
fn key_of(fault: &ValidationError) -> Option<StepKey> {
    match fault {
        ValidationError::SelfNeed { step }
        | ValidationError::UnknownNeed { step, .. }
        | ValidationError::DuplicateNeed { step, .. }
        | ValidationError::BlankProbe { step } => Some(StepKey::Step(step.clone())),
        ValidationError::NulCharacter { step, .. }
        | ValidationError::BlankRun { step }
        | ValidationError::MissingTimeout { step }
        | ValidationError::ZeroTimeout { step }
        | ValidationError::DuplicateSecret { step, .. } => Some(step.clone()),
        _ => None,
    }
}

/// The message rules of the test cases, which hold for every fault of every case: M2 to M6,
/// G4 and the key of section 4.
pub fn check_fault(fault: &ValidationError) {
    let text = fault.to_string();
    let length = text.chars().count();
    assert!(length <= 400, "{length} characters: {text}");
    assert!(
        !text
            .chars()
            .any(|character| character.is_control()
                || matches!(character, '\u{2028}' | '\u{2029}')),
        "a control character or a line separator in {text:?}"
    );
    assert!(
        text.chars()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit()),
        "the start of {text:?}"
    );
    assert!(!text.ends_with('.'), "a full stop at the end of {text:?}");

    let step = fault.step();
    assert_eq!(step, key_of(fault), "step() of {fault:?}");
    let message = fault.message();
    match &step {
        None => assert_eq!(message, text, "message() of {fault:?}"),
        Some(key) => assert_eq!(
            text,
            format!("{key}: {message}"),
            "the key and message() of {fault:?}"
        ),
    }

    let finding = fault.finding();
    assert_eq!(finding.layer, CheckLayer::File, "finding() of {fault:?}");
    assert_eq!(finding.step, step, "finding() of {fault:?}");
    assert_eq!(finding.message, message, "finding() of {fault:?}");
    assert_eq!(finding.to_string(), text, "finding() of {fault:?}");

    assert!(fault.source().is_none(), "source() of {fault:?}");
}

/// `check_bytes` of the bytes, called twice (G1), with its hash checked (F1) and `findings()`
/// compared with those of its error (F3).
pub fn checked(bytes: &[u8]) -> FileCheck {
    let check = check_bytes(bytes);
    assert_eq!(check_bytes(bytes), check, "{}", shown(bytes));
    assert_eq!(check.hash, ContentHash::of(bytes), "{}", shown(bytes));
    let findings = check.findings();
    match &check.result {
        Ok(_) => assert!(findings.is_empty(), "{}", shown(bytes)),
        Err(error) => assert_eq!(findings, error.findings(), "{}", shown(bytes)),
    }
    for finding in &findings {
        assert_eq!(finding.layer, CheckLayer::File, "{}", shown(bytes));
    }
    check
}

/// “The check of both functions” of the test cases: what `check_bytes` says about a file whose
/// workflow and faults are known (F1 to F3).
fn check_both(file: &str, workflow: &Workflow, faults: &[ValidationError]) {
    let check = checked(file.as_bytes());
    if faults.is_empty() {
        assert_eq!(
            check.result.as_ref(),
            Ok(workflow),
            "{}",
            shown(file.as_bytes())
        );
    } else {
        assert_eq!(
            check.result,
            Err(FileError::Invalid(faults.to_vec())),
            "{}",
            shown(file.as_bytes())
        );
    }
    let findings: Vec<_> = faults.iter().map(ValidationError::finding).collect();
    assert_eq!(check.findings(), findings, "{}", shown(file.as_bytes()));
}

/// The faults of a file that must read: `validate` of the workflow that `parse` gives. Every
/// file of every case goes through here, so every one of them is also validated twice (G1),
/// checked through `check_bytes` (F1 to F3), and every fault is held against the message rules.
pub fn faults_of(file: &str) -> Vec<ValidationError> {
    let workflow = match parse(file) {
        Ok(workflow) => workflow,
        Err(error) => panic!(
            "the file did not read: {error:?}\n{error}\n{}",
            shown(file.as_bytes())
        ),
    };
    let faults = validate(&workflow);
    assert_eq!(validate(&workflow), faults, "{}", shown(file.as_bytes()));
    assert!(
        faults.len() <= 101,
        "{} faults: {}",
        faults.len(),
        shown(file.as_bytes())
    );
    for fault in &faults {
        check_fault(fault);
    }
    check_both(file, &workflow, &faults);
    faults
}

/// The `Display` texts of the faults, in order.
pub fn texts(faults: &[ValidationError]) -> Vec<String> {
    faults.iter().map(ToString::to_string).collect()
}

/// Checks that the file has exactly these faults, by their `Display` texts, in this order.
/// Gives the faults, for a case that also compares their values.
pub fn assert_faults<T: AsRef<str>>(file: &str, expected: &[T]) -> Vec<ValidationError> {
    let faults = faults_of(file);
    let expected: Vec<String> = expected
        .iter()
        .map(|text| text.as_ref().to_string())
        .collect();
    assert_eq!(texts(&faults), expected, "{}", shown(file.as_bytes()));
    faults
}

/// Checks that the file has no fault.
pub fn assert_none(file: &str) {
    assert_faults::<&str>(file, &[]);
}

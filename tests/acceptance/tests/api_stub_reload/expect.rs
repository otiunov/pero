//! What a case expects of a reload, as `test-cases.md` writes it: the entries of the answer
//! with the words of their findings, and the words of the state afterwards.
//!
//! An `accepted` and a `removed` entry are compared whole. Of a `rejected` entry the space, the
//! file, the workflow, the outcome and the version are compared with the values of the case,
//! and the findings as their word says:
//!
//! - `L1`: equal to what `pero_workflow::check_bytes` returns in the test for the same bytes;
//! - `F`: equal to the findings that `workflow_check` of the same stub gave right before the
//!   reload (016, B39, B25 and B26), whose messages are checked for their form only;
//! - `FU` and `FS`: the messages that the case seeded, compared whole;
//! - `also(…)`: the layer, no step, and the form of a message that holds the workflow and the
//!   path. The message is compared with no text (F2, F3).

use pero_contracts::WorkflowName;
use pero_contracts::api::{AcceptedVersion, CheckFinding, CheckLayer, ReloadOutcome, ReloadedFile};

use pero_api::stub::Seed;

use crate::support::{
    Answer, BOB, Started, assert_is, detail_of, files_of, form, form_naming, fs, fu, listed,
    no_workflow, path, rec, report_of, root, show, space, space_of, t1, workflow,
};

// ---------------------------------------------------------------------------------------
// The entries of an answer
// ---------------------------------------------------------------------------------------

/// How the findings of an expected entry are compared.
#[derive(Debug, Clone)]
pub enum Want {
    /// Exactly these findings, in this order: the entry is compared whole.
    Whole(Vec<CheckFinding>),
    /// `also(p1)`, `also(p2)`, …: one finding for each of these paths, in this order, each
    /// checked for its form.
    Also(Vec<String>),
}

/// An expected entry of an answer of `daemon_reload`.
#[derive(Debug, Clone)]
pub struct Expected {
    pub space: String,
    pub file: String,
    pub workflow: Option<String>,
    pub outcome: ReloadOutcome,
    pub version: Option<u32>,
    pub want: Want,
}

impl Expected {
    /// The same entry in another space than the one that its path gives it.
    pub fn in_space(mut self, name: &str) -> Expected {
        name.clone_into(&mut self.space);
        self
    }
}

fn entry(
    file: &str,
    name: Option<&str>,
    outcome: ReloadOutcome,
    version: Option<u32>,
    want: Want,
) -> Expected {
    Expected {
        space: space_of(file).to_owned(),
        file: path(file),
        workflow: name.map(str::to_owned),
        outcome,
        version,
        want,
    }
}

/// `accepted(file, workflow, version)` of the test cases, with the file as they write it.
pub fn accepted(file: &str, name: &str, version: u32) -> Expected {
    entry(
        file,
        Some(name),
        ReloadOutcome::Accepted,
        Some(version),
        Want::Whole(Vec::new()),
    )
}

/// `removed(file, workflow, version)` of the test cases.
pub fn removed(file: &str, name: &str, version: u32) -> Expected {
    entry(
        file,
        Some(name),
        ReloadOutcome::Removed,
        Some(version),
        Want::Whole(Vec::new()),
    )
}

/// `rejected(file, workflow, version; findings)` of the test cases, where `None` is `–`.
pub fn rejected(file: &str, name: Option<&str>, version: Option<u32>, want: Want) -> Expected {
    entry(file, name, ReloadOutcome::Rejected, version, want)
}

/// One finding with the layer `file` and no step for each message, in their order: what RL5
/// and RL6 make of the messages that a seed gives.
pub fn file_findings(messages: &[String]) -> Vec<CheckFinding> {
    messages
        .iter()
        .map(|message| CheckFinding {
            layer: CheckLayer::File,
            step: None,
            message: message.clone(),
        })
        .collect()
}

/// `L1` of the test cases: the findings of layer 1 for these bytes, computed in the test with
/// the function that the stub calls. They are not empty, and each has the layer `file`.
#[track_caller]
pub fn l1(bytes: &[u8]) -> Want {
    let findings = pero_workflow::check_bytes(bytes).findings();
    assert!(
        !findings.is_empty(),
        "the {} bytes pass layer 1, and the case needs a file that fails it",
        bytes.len()
    );
    for finding in &findings {
        assert_eq!(finding.layer, CheckLayer::File, "{finding:?}");
    }
    Want::Whole(findings)
}

/// `FU` of the test cases, for the entry of this path.
pub fn fu_at(file: &str) -> Want {
    Want::Whole(file_findings(&fu(&path(file))))
}

/// `FS` of the test cases, for the entry of this folder.
pub fn fs_at(folder: &str) -> Want {
    Want::Whole(file_findings(&fs(&path(folder))))
}

/// `also(p1)`, `also(p2)`, … of the test cases, with the paths as they write them.
pub fn also(files: &[&str]) -> Want {
    Want::Also(files.iter().map(|file| path(file)).collect())
}

/// `F` of the test cases: the findings of the report that `check(bob, space, text,
/// root(file))` answers on this stub now, which is right before the reload. The report ran two
/// layers, its findings are not empty, the message of each has the form of 016, B28, and the
/// message of at least one holds the name that the space lacks.
#[track_caller]
pub fn layer_2(what: &str, started: &Started, file: &str, text: &str, lacked: &str) -> Want {
    let space_name = space_of(file);
    let what = format!("{what}: check(bob, {space_name}, the text at {file}, its root)");
    let answer = started.check(BOB, space_name, text, &root(&path(file)));
    let report = report_of(&what, &answer);
    assert_eq!(
        report.layers,
        [CheckLayer::File, CheckLayer::Environment],
        "{what}: {}",
        show(&answer)
    );
    assert!(!report.findings.is_empty(), "{what}: {}", show(&answer));
    for finding in &report.findings {
        assert!(
            form(&finding.message),
            "{what}: a message has not the form of 016, B28: {finding:?}"
        );
    }
    assert!(
        report
            .findings
            .iter()
            .any(|finding| form_naming(&finding.message, lacked)),
        "{what}: no message holds {lacked}, which the space lacks: {}",
        show(&answer)
    );
    Want::Whole(report.findings)
}

/// One entry of an answer against what the case expects of it.
#[track_caller]
fn assert_entry(what: &str, found: &ReloadedFile, expected: &Expected) {
    let head = |findings: Vec<CheckFinding>| ReloadedFile {
        space: space(&expected.space),
        file: Some(expected.file.clone()),
        workflow: expected.workflow.as_deref().map(workflow),
        outcome: expected.outcome,
        version: expected.version,
        findings,
    };
    match &expected.want {
        Want::Whole(findings) => {
            let whole = head(findings.clone());
            assert!(
                *found == whole,
                "{what}:\n  the entry is {found:?}\n  expected     {whole:?}"
            );
        }
        Want::Also(files) => {
            // Everything but the findings, compared with the values of the case.
            let rest = head(found.findings.clone());
            assert!(
                *found == rest,
                "{what}:\n  the entry is {found:?}\n  expected     {rest:?}, whatever the messages say"
            );
            let Some(name) = expected.workflow.as_deref() else {
                panic!("{what}: an entry with also(…) names a workflow in every case");
            };
            assert_eq!(
                found.findings.len(),
                files.len(),
                "{what}: one finding for every other file that names {name}: {:?}",
                found.findings
            );
            for (finding, other) in found.findings.iter().zip(files) {
                assert_eq!(
                    finding.layer,
                    CheckLayer::Environment,
                    "{what}: {finding:?}"
                );
                assert!(finding.step.is_none(), "{what}: {finding:?}");
                assert!(
                    form_naming(&finding.message, name),
                    "{what}: the message has not the form of 016, B28 or does not hold {name}: {finding:?}"
                );
                assert!(
                    form_naming(&finding.message, other),
                    "{what}: the message does not hold {other}: {:?}",
                    found.findings
                );
            }
        }
    }
}

/// “→ files `E1`, `E2`, …” of the test cases: the status is 200, the body reads as an answer
/// of `daemon_reload`, and its `files` are exactly these entries in this order. Returns the
/// entries of the answer.
#[track_caller]
pub fn assert_files(what: &str, got: &Answer, expected: &[Expected]) -> Vec<ReloadedFile> {
    let files = files_of(what, got);
    assert_eq!(
        files.len(),
        expected.len(),
        "{what}: the answer has not the {} entries of the case: {}",
        expected.len(),
        show(got)
    );
    for (index, (found, wanted)) in files.iter().zip(expected).enumerate() {
        assert_entry(&format!("{what}, entry {}", index + 1), found, wanted);
    }
    files
}

/// An *entry of an unstated folder* of a space (case 66): an entry with that space, the
/// outcome `rejected`, no `workflow` and no `version`, a `file` that starts with `/` and does
/// not end with `/`, and at least one finding, each with the layer `file`, no `step` and a
/// message for which `form(m)` holds. Neither the path nor a message is compared with a text:
/// both are the model's (RL4).
#[track_caller]
pub fn assert_unstated(what: &str, found: &ReloadedFile, space_name: &str) {
    assert_eq!(found.space, space(space_name), "{what}: {found:?}");
    assert_eq!(found.outcome, ReloadOutcome::Rejected, "{what}: {found:?}");
    assert!(found.workflow.is_none(), "{what}: {found:?}");
    assert!(found.version.is_none(), "{what}: {found:?}");
    assert!(
        matches!(&found.file, Some(file) if file.starts_with('/') && !file.ends_with('/')),
        "{what}: the file is no absolute path without a / at its end: {found:?}"
    );
    assert!(!found.findings.is_empty(), "{what}: {found:?}");
    for finding in &found.findings {
        assert_eq!(finding.layer, CheckLayer::File, "{what}: {finding:?}");
        assert!(finding.step.is_none(), "{what}: {finding:?}");
        assert!(form(&finding.message), "{what}: {finding:?}");
    }
}

// ---------------------------------------------------------------------------------------
// The state after a reload
// ---------------------------------------------------------------------------------------

/// One word of the column “State afterwards”, about one workflow of one space.
#[derive(Debug, Clone)]
pub enum Word {
    Kept(String),
    Gone(String),
    Moved(String, String),
    New {
        name: String,
        version: u32,
        text: String,
        file: String,
    },
}

/// `kept(w)` of the test cases.
pub fn kept(name: &str) -> Word {
    Word::Kept(name.to_owned())
}

/// `gone(w)` of the test cases.
pub fn gone(name: &str) -> Word {
    Word::Gone(name.to_owned())
}

/// `moved(w, file)` of the test cases, with the file as they write it.
pub fn moved(name: &str, file: &str) -> Word {
    Word::Moved(name.to_owned(), file.to_owned())
}

/// `new(w, v, TEXT, file)` of the test cases, for a reload by `bob` at `T1`.
pub fn new(name: &str, version: u32, text: &str, file: &str) -> Word {
    Word::New {
        name: name.to_owned(),
        version,
        text: text.to_owned(),
        file: file.to_owned(),
    }
}

/// The words of one space, after a reload by `bob` at `T1`: each word, and that the space has
/// no workflow but those of the words `kept`, `moved` and `new`, which `list(bob, space)`
/// names in the order of the names. `before` is the snapshot that the case took right before
/// the reload.
#[track_caller]
pub fn assert_words(
    what: &str,
    started: &Started,
    before: &Seed,
    space_name: &str,
    words: &[Word],
) {
    let after = started.snapshot();
    let s = space(space_name);
    let mut left: Vec<WorkflowName> = Vec::new();
    for word in words {
        match word {
            Word::Kept(name) => {
                let w = workflow(name);
                assert!(
                    before.accepted_workflow(&s, &w).is_some(),
                    "{what}: the space {space_name} had no workflow {name} before the reload: the words of the case are wrong"
                );
                assert_eq!(
                    after.accepted_workflow(&s, &w),
                    before.accepted_workflow(&s, &w),
                    "{what}: kept({name}) in {space_name}: the record"
                );
                assert_eq!(
                    after.workflow_yaml(&s, &w),
                    before.workflow_yaml(&s, &w),
                    "{what}: kept({name}) in {space_name}: the text"
                );
                left.push(w);
            }
            Word::Gone(name) => {
                let w = workflow(name);
                assert_eq!(
                    after.accepted_workflow(&s, &w),
                    None,
                    "{what}: gone({name}) in {space_name}: the record"
                );
                assert_eq!(
                    after.workflow_yaml(&s, &w),
                    None,
                    "{what}: gone({name}) in {space_name}: the text"
                );
                assert_is(
                    &format!(
                        "{what}: gone({name}) in {space_name}: show(bob, {space_name}, {name})"
                    ),
                    &started.show(BOB, space_name, name),
                    &no_workflow(name, space_name),
                );
            }
            Word::Moved(name, file) => {
                let w = workflow(name);
                let Some(mut record) = before.accepted_workflow(&s, &w).cloned() else {
                    panic!(
                        "{what}: the space {space_name} had no workflow {name} before the reload: the words of the case are wrong"
                    );
                };
                let file = path(file);
                record.source_root = Some(root(&file));
                record.source_file = Some(file);
                assert_eq!(
                    after.accepted_workflow(&s, &w),
                    Some(&record),
                    "{what}: moved({name}) in {space_name}: the record"
                );
                assert_eq!(
                    after.workflow_yaml(&s, &w),
                    before.workflow_yaml(&s, &w),
                    "{what}: moved({name}) in {space_name}: the text"
                );
                left.push(w);
            }
            Word::New {
                name,
                version,
                text,
                file,
            } => {
                let w = workflow(name);
                let record = rec(space_name, name, *version, text, t1(), "bob", file);
                assert_eq!(
                    after.accepted_workflow(&s, &w),
                    Some(&record),
                    "{what}: new({name}) in {space_name}: the record"
                );
                assert_eq!(
                    after.workflow_yaml(&s, &w),
                    Some(text.as_str()),
                    "{what}: new({name}) in {space_name}: the text"
                );
                let shown =
                    format!("{what}: new({name}) in {space_name}: show(bob, {space_name}, {name})");
                let detail = detail_of(&shown, &started.show(BOB, space_name, name));
                assert_eq!(&detail.yaml, text, "{shown}");
                assert_eq!(
                    detail.summary.accepted,
                    AcceptedVersion::new(&record),
                    "{shown}"
                );
                left.push(w);
            }
        }
    }
    left.sort();
    let names: Vec<String> = left.iter().map(ToString::to_string).collect();
    let what = format!("{what}: list(bob, {space_name})");
    assert_eq!(
        listed(&what, &started.list(BOB, space_name)),
        names,
        "{what}: the space has exactly the workflows of the words kept, moved and new"
    );
}

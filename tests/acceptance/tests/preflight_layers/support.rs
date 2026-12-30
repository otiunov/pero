//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code, so nothing here comes from the helpers of another target.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use pero_config::{Pool, PoolOwner, SecretLineError, SecretsError};
use pero_contracts::api::{CheckFinding, CheckLayer, CheckedCommand};
use pero_contracts::workflow::{Hook, PoolName, ResultCheck, SecretName, Step, VarName, Workflow};
use pero_contracts::{Duration, SpaceName};
use pero_preflight::{
    CheckEnvironment, EnvironmentCheck, FileReport, check_environment, check_file,
};
use tempfile::TempDir;

// ---------------------------------------------------------------------------------------------
// Texts of the test cases
// ---------------------------------------------------------------------------------------------

/// `BASE` of the test cases.
pub const BASE: &str = "\
format: 1
name: w
steps:
  - id: a
    timeout: 1m
    run: tool
";

/// `FULL` of the test cases.
pub const FULL: &str = "\
format: 1
name: portal-export
vars: [PORTAL_API_URL]
defaults:
  timeout: 10m
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    pool: db
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json
  - id: load
    needs: [fetch]
    workdir: ./loader
    run: ./load.sh
on_failure:
  - run: ./quarantine_files.sh
notify:
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
";

/// `LISTS` of the test cases.
pub const LISTS: &str = "\
format: 1
name: w
steps:
  - id: z
    timeout: 1m
    run: tool
  - id: a
    timeout: 1m
    run: tool
on_success:
  - run: tool
    timeout: 1m
always:
  - run: tool
    timeout: 1m
  - run: nope
    timeout: 1m
notify:
  failed:
    - run: tool
      timeout: 1m
";

/// `LISTS-R` of the test cases: `LISTS` with the line `  mode: replace` after `notify:`.
pub fn lists_r() -> String {
    let text = LISTS.replace("notify:\n", "notify:\n  mode: replace\n");
    assert_ne!(text, LISTS, "LISTS has no line notify:");
    text
}

/// `NAMES` of the test cases.
pub const NAMES: &str = "\
format: 1
name: w
vars: [B_URL, A_URL]
steps:
  - id: a
    timeout: 1m
    run: tool
    secrets: [TOKEN, OTHER]
    pool: db
  - id: b
    timeout: 1m
    run: tool
    secrets: [TOKEN]
on_failure:
  - run: tool
    timeout: 1m
    secrets: [HOOK_KEY]
";

/// `STEPS(n)` of the test cases: n steps with the ids `s0` to `s{n-1}`, each with
/// `timeout: 1m`, `run: nope` and `pool: p`.
pub fn steps_text(n: usize) -> String {
    let mut text = String::from("format: 1\nname: w\nsteps:\n");
    for i in 0..n {
        text.push_str(&format!(
            "  - id: s{i}\n    timeout: 1m\n    run: nope\n    pool: p\n"
        ));
    }
    text
}

/// The message M19.
pub const M19: &str =
    "more than 100 faults were found in the environment, and only the first 100 are listed";

/// The end of the messages M10 and M11 that follows the quoted word.
const NO_FOLDER: &str = ", which is in no folder of the PATH that the configuration gives to steps";

/// The hint that M11 adds to M10.
const WRITE_DOT_SLASH: &str =
    "; to run the file of that name in the working directory, write ./ in front of it";

/// The `Display` text of a finding with M10: the key, the field `run` or `probe`, and the
/// word as `Q` writes it, quotes included.
pub fn nopath_of(key: &str, field: &str, quoted: &str) -> String {
    format!("{key}: {field} starts with the program {quoted}{NO_FOLDER}")
}

/// `NOPATH(word)` of the test cases: M10 for the field `run` of the step `a`.
pub fn nopath(word: &str) -> String {
    nopath_of("a", "run", &format!("\"{word}\""))
}

/// `HINT(word)` of the test cases: `NOPATH(word)` followed by the hint of M11.
pub fn hint(word: &str) -> String {
    format!("{}{WRITE_DOT_SLASH}", nopath(word))
}

/// A text followed by the hint of M11.
pub fn with_hint(text: &str) -> String {
    format!("{text}{WRITE_DOT_SLASH}")
}

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// A space name of a test.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// The space of `ENV`: `archive`.
pub fn archive() -> SpaceName {
    space("archive")
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// Secret names of a test, in the order given.
pub fn secrets(names: &[&str]) -> Vec<SecretName> {
    names.iter().map(|name| secret(name)).collect()
}

/// A variable name of a test.
pub fn var(name: &str) -> VarName {
    match VarName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a variable that cannot exist: {error}"),
    }
}

/// A pool name of a test.
pub fn pool(name: &str) -> PoolName {
    match PoolName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a pool that cannot exist: {error}"),
    }
}

/// A pool of the daemon with the limit 1: what a pool is when a case only says that the
/// space holds it.
pub fn some_pool() -> Pool {
    Pool {
        owner: PoolOwner::Daemon,
        limit: 1,
    }
}

/// `hook(run, workdir, [secrets])` of the test cases: a `Hook` with these members and the
/// `timeout` 30s.
pub fn hook_with(run: &str, workdir: Option<&str>, secret_names: &[&str]) -> Hook {
    Hook {
        workdir: workdir.map(str::to_owned),
        run: run.to_owned(),
        timeout: Some(Duration::from_secs(30)),
        secrets: secrets(secret_names),
    }
}

/// `hook(run)` of the test cases.
pub fn hook(run: &str) -> Hook {
    hook_with(run, None, &[])
}

/// `hook(run, workdir)` of the test cases.
pub fn hook_in(run: &str, workdir: &str) -> Hook {
    hook_with(run, Some(workdir), &[])
}

/// The path that `READ` and `LINE` of the test cases name.
const SECRETS_FILE: &str = "/etc/pero/spaces.d/archive.env";

/// `READ` of the test cases. Nothing is at the path, and nothing looks at it.
pub fn read_error() -> SecretsError {
    SecretsError::Read {
        space: archive(),
        file: SECRETS_FILE.to_owned(),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "made up"),
    }
}

/// `LINE` of the test cases.
pub fn line_error() -> SecretsError {
    SecretsError::Line {
        space: archive(),
        file: SECRETS_FILE.to_owned(),
        line: 3,
        source: SecretLineError::NoEquals,
    }
}

/// The message of `LINE`, as the cases 18 and 19 expect it.
pub const LINE_MESSAGE: &str = "the secrets file /etc/pero/spaces.d/archive.env of the space archive is not valid at line 3: the line is not a comment and has no '='";

// ---------------------------------------------------------------------------------------------
// Workflows
// ---------------------------------------------------------------------------------------------

/// `Y(text)` of the test cases: `pero_workflow::check_bytes(text.as_bytes()).result`, which
/// must be `Ok`.
pub fn y(text: &str) -> Workflow {
    match pero_workflow::check_bytes(text.as_bytes()).result {
        Ok(workflow) => workflow,
        Err(error) => panic!("the text of a case does not pass layer 1: {error}\n{text}"),
    }
}

/// `W` of the test cases: `Y(BASE)`.
pub fn w() -> Workflow {
    y(BASE)
}

/// “`W` with …”: `W` after the test has set fields of `steps[0]`. A text reaches the function
/// under test exactly as the case gives it, without the quoting of YAML.
pub fn w_with(change: impl FnOnce(&mut Step)) -> Workflow {
    let mut workflow = w();
    match workflow.steps.first_mut() {
        Some(step) => change(step),
        None => panic!("BASE has no step"),
    }
    workflow
}

/// “`W` with `run` = …”.
pub fn w_run(run: &str) -> Workflow {
    w_with(|step| step.run = run.to_owned())
}

/// “`W` with `workdir` = …”.
pub fn w_workdir(workdir: &str) -> Workflow {
    w_with(|step| step.workdir = Some(workdir.to_owned()))
}

/// “`W` with `workdir` = … and `run` = …”.
pub fn w_in(workdir: &str, run: &str) -> Workflow {
    w_with(|step| {
        step.workdir = Some(workdir.to_owned());
        step.run = run.to_owned();
    })
}

/// A result check with these two texts.
pub fn result_check(file: &str, schema: &str) -> Option<ResultCheck> {
    Some(ResultCheck {
        file: file.to_owned(),
        schema: schema.to_owned(),
    })
}

// ---------------------------------------------------------------------------------------------
// The environment
// ---------------------------------------------------------------------------------------------

/// The values that a `CheckEnvironment` borrows from, owned by the test.
#[derive(Debug)]
pub struct Env {
    pub space: SpaceName,
    pub vars: BTreeMap<VarName, String>,
    pub pools: BTreeMap<PoolName, Pool>,
    pub secrets: Result<BTreeSet<SecretName>, SecretsError>,
    pub apps_roots: Vec<String>,
    pub path: String,
    pub notify_failed: Vec<Hook>,
    pub notify_recovered: Vec<Hook>,
    pub source_root: Option<String>,
}

impl Env {
    /// `ENV` of the test cases for the case folder `t`: the space `archive`, no variable, no
    /// pool, `Ok` of an empty set of secrets, the apps roots `OWN` and `MAIN`, the `path`
    /// `<t>/bin:<t>/bin2`, no default notification and the source root `SRC`.
    pub fn of(t: &str) -> Env {
        Env {
            space: archive(),
            vars: BTreeMap::new(),
            pools: BTreeMap::new(),
            secrets: Ok(BTreeSet::new()),
            apps_roots: vec![format!("{t}/own"), format!("{t}/main")],
            path: format!("{t}/bin:{t}/bin2"),
            notify_failed: Vec::new(),
            notify_recovered: Vec::new(),
            source_root: Some(format!("{t}/src")),
        }
    }

    /// The `CheckEnvironment` of these values, built as a struct literal of its nine fields.
    pub fn get(&self) -> CheckEnvironment<'_> {
        CheckEnvironment {
            space: &self.space,
            vars: &self.vars,
            pools: &self.pools,
            secrets: self.secrets.as_ref(),
            apps_roots: &self.apps_roots,
            path: &self.path,
            notify_failed: &self.notify_failed,
            notify_recovered: &self.notify_recovered,
            source_root: self.source_root.as_deref(),
        }
    }

    /// “`vars` holds …”: these names, each with the empty text as its value.
    pub fn set_vars(&mut self, names: &[&str]) {
        self.vars = names
            .iter()
            .map(|name| (var(name), String::new()))
            .collect();
    }

    /// “`pools` holds …”: these names, each as a pool of the daemon with the limit 1.
    pub fn set_pools(&mut self, names: &[&str]) {
        self.pools = names.iter().map(|name| (pool(name), some_pool())).collect();
    }

    /// “The secrets `A`, `B`”: `secrets` is `Ok` of the set of these names.
    pub fn set_secrets(&mut self, names: &[&str]) {
        self.secrets = Ok(names.iter().map(|name| secret(name)).collect());
    }
}

// ---------------------------------------------------------------------------------------------
// The case folder
// ---------------------------------------------------------------------------------------------

/// The longest `t` that the expected texts stand: case 114 expects a start of a message of
/// 140 characters and `t`, which must stand before the cut at 300 characters (design
/// review 2, finding 6 (c)).
const MAX_T_CHARS: usize = 150;

/// Whether a character is a plain character of P2: a letter, a digit, `_`, `-`, `.`, `/` or
/// `+`.
fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '+')
}

/// The case folder of the test cases with `ENV`: a new temporary folder with the five empty
/// folders `OWN`, `MAIN`, `SRC`, `BIN` and `BIN2`, removed when the value is dropped. Its
/// path `t` is used as a text, as `tempfile` gives it, and is never made canonical.
pub struct Scene {
    t: String,
    /// `ENV`, which a case changes where it names a field.
    pub env: Env,
    _folder: TempDir,
}

impl Scene {
    /// A new case folder.
    pub fn new() -> Scene {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create a temporary folder: {error}"),
        };
        let t = match folder.path().to_str() {
            Some(t) => t.to_owned(),
            None => panic!(
                "the temporary folder {} is not valid UTF-8",
                folder.path().display()
            ),
        };
        // `t` stands in a command text (case 60) and in every `path`, where a blank, a colon
        // or another character would change the answer.
        assert!(
            t.starts_with('/') && t.chars().all(is_plain),
            "the temporary folder {t:?} does not start with / or is not made of plain \
             characters only (letters, digits, _ - . / +), which the expected texts of the \
             acceptance tests of 220-preflight-layers rely on: point TMPDIR to a folder whose \
             path is made of these characters"
        );
        assert!(
            !t.ends_with('/') && t.split('/').all(|part| part != ".."),
            "the temporary folder {t:?} ends with / or has a part \"..\", which the expected \
             texts of the acceptance tests of 220-preflight-layers do not stand"
        );
        assert!(
            t.chars().count() <= MAX_T_CHARS,
            "the temporary folder {t:?} has more than {MAX_T_CHARS} characters, and the \
             expected texts of the acceptance tests of 220-preflight-layers would be cut \
             inside it: point TMPDIR to a folder with a shorter path"
        );
        let scene = Scene {
            env: Env::of(&t),
            t,
            _folder: folder,
        };
        for name in ["own", "main", "src", "bin", "bin2"] {
            scene.dir(name);
        }
        scene
    }

    /// `<t>`.
    pub fn t(&self) -> &str {
        &self.t
    }

    /// `<t>/<rest>`.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.t)
    }

    /// A text of the test cases with the case folder in the place of every `<t>`.
    pub fn fill(&self, text: &str) -> String {
        text.replace("<t>", &self.t)
    }

    // -- Writing: paths are relative to `t` ------------------------------------------------

    /// `dir(p)`: creates the folder with the folders above it.
    pub fn dir(&self, p: &str) {
        let path = self.at(p);
        if let Err(error) = fs::create_dir_all(&path) {
            panic!("cannot create the folder {path:?}: {error}");
        }
    }

    /// Writes a file with these bytes and this mode, creating the folders above it.
    pub fn write(&self, p: &str, bytes: &[u8], mode: u32) {
        let path = self.at(p);
        match Path::new(&path).parent() {
            Some(above) => {
                if let Err(error) = fs::create_dir_all(above) {
                    panic!("cannot create the folder above {path:?}: {error}");
                }
            }
            None => panic!("the path {path:?} has no folder above it"),
        }
        if let Err(error) = fs::write(&path, bytes) {
            panic!("cannot write the file {path:?}: {error}");
        }
        self.mode(p, mode);
    }

    /// `file(p)`: writes a file with the one byte `x` and the mode `0o644`.
    pub fn file(&self, p: &str) {
        self.write(p, b"x", 0o644);
    }

    /// `prog(p)`: writes a file with the one byte `x` and the mode `0o755`. Nothing ever
    /// starts it.
    pub fn prog(&self, p: &str) {
        self.write(p, b"x", 0o755);
    }

    /// `mode(p, m)`: sets the mode with `std::fs::set_permissions`.
    pub fn mode(&self, p: &str, mode: u32) {
        let path = self.at(p);
        if let Err(error) = fs::set_permissions(&path, fs::Permissions::from_mode(mode)) {
            panic!("cannot set the mode of {path:?} to {mode:04o}: {error}");
        }
    }

    /// `mode(p, 0o000)` for a folder: takes every permission away until the returned guard is
    /// dropped, which sets `0o755` again. A test keeps the result of the call under test,
    /// drops the guard and only then checks the result.
    pub fn lock(&self, p: &str) -> ModeGuard {
        let guard = ModeGuard { path: self.at(p) };
        self.mode(p, 0o000);
        guard
    }

    /// `link(p, target)`: creates a symbolic link at `p`. The target is written out in full
    /// and goes into the link as it is given.
    pub fn link(&self, p: &str, target: &str) {
        let path = self.at(p);
        if let Err(error) = std::os::unix::fs::symlink(target, &path) {
            panic!("cannot create the link {path:?} to {target:?}: {error}");
        }
    }

    /// `pipe(p)`: creates a named pipe with the command `mkfifo` and checks that the command
    /// succeeded. Nothing ever opens the pipe.
    pub fn pipe(&self, p: &str) {
        let path = self.at(p);
        // `mkfifo` ends at once; `status` runs it to its end and collects it.
        let status = match Command::new("mkfifo")
            .arg(&path)
            .stdin(Stdio::null())
            .status()
        {
            Ok(status) => status,
            Err(error) => panic!("cannot run mkfifo: {error}"),
        };
        assert!(status.success(), "mkfifo {path:?} ended with {status}");
        let kind = match fs::symlink_metadata(&path) {
            Ok(about) => about.file_type(),
            Err(error) => panic!("cannot ask about the pipe {path:?}: {error}"),
        };
        assert!(kind.is_fifo(), "mkfifo {path:?} made no named pipe");
    }

    /// Whether anything is at `<t>/<p>`, a link that leads nowhere included.
    pub fn exists(&self, p: &str) -> bool {
        fs::symlink_metadata(self.at(p)).is_ok()
    }

    // -- Calling ---------------------------------------------------------------------------

    /// `check(w)` of the test cases: `check_environment(&w, &ENV)`, with the helper of “Every
    /// answer”.
    pub fn check(&self, workflow: &Workflow) -> EnvironmentCheck {
        check(workflow, &self.env)
    }

    /// `check(w)` for an answer whose expected text ends with a path that ends with a full
    /// stop: the last check of “Every answer” is left out. Only the third pair of case 75
    /// and case 113 call this.
    pub fn check_ending_with_a_value(&self, workflow: &Workflow) -> EnvironmentCheck {
        let answer = check_environment(workflow, &self.env.get());
        every_environment_answer(&answer, FullStop::Allowed);
        answer
    }

    /// `check_file(bytes, &ENV)`, with the helper of “Every answer”.
    pub fn check_file(&self, bytes: &[u8]) -> FileReport {
        file_report(bytes, &self.env)
    }

    // -- Expected values -------------------------------------------------------------------

    /// “Findings: …”: the `Display` texts of the findings are exactly these, in this order,
    /// with the case folder in the place of `<t>`.
    pub fn assert_findings(&self, what: &str, findings: &[CheckFinding], expected: &[&str]) {
        let expected: Vec<String> = expected.iter().map(|text| self.fill(text)).collect();
        assert_eq!(texts(findings), expected, "{what}: the findings");
    }

    /// “Commands: a → `<t>/own`; b → -”: the commands are exactly these, in this order, each
    /// as the `Display` text of `step` and the `workdir`, with `-` for `None` and the case
    /// folder in the place of `<t>`.
    pub fn assert_commands(
        &self,
        what: &str,
        commands: &[CheckedCommand],
        expected: &[(&str, &str)],
    ) {
        let found: Vec<(String, Option<String>)> = commands
            .iter()
            .map(|command| (command.step.to_string(), command.workdir.clone()))
            .collect();
        let expected: Vec<(String, Option<String>)> = expected
            .iter()
            .map(|(step, workdir)| {
                let workdir = match *workdir {
                    "-" => None,
                    path => Some(self.fill(path)),
                };
                ((*step).to_owned(), workdir)
            })
            .collect();
        assert_eq!(found, expected, "{what}: the commands");
    }
}

/// Gives a folder its mode `0o755` back when it is dropped, also when the test fails in
/// between, so that the temporary folder can always be removed.
pub struct ModeGuard {
    path: String,
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o755));
    }
}

// ---------------------------------------------------------------------------------------------
// Calling, and the helper of “Every answer”
// ---------------------------------------------------------------------------------------------

/// `check_environment(&w, &env)`, with the helper of “Every answer”.
pub fn check(workflow: &Workflow, env: &Env) -> EnvironmentCheck {
    let answer = check_environment(workflow, &env.get());
    every_environment_answer(&answer, FullStop::Refused);
    answer
}

/// `check_file(bytes, &env)`, with the helper of “Every answer” for the messages.
pub fn file_report(bytes: &[u8], env: &Env) -> FileReport {
    let answer = check_file(bytes, &env.get());
    every_message(&answer.report.findings, FullStop::Refused);
    answer
}

/// Whether the last check of “Every answer” is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullStop {
    /// No message ends with a full stop unless it ends with `...`.
    Refused,
    /// The check is left out: the expected text ends with a value that ends with a full stop.
    Allowed,
}

/// Whether `B` of the specification replaces the character: those for which
/// `char::is_control` is true, U+2028 to U+202E and U+2066 to U+2069.
pub fn is_replaced(c: char) -> bool {
    c.is_control()
        || ('\u{2028}'..='\u{202e}').contains(&c)
        || ('\u{2066}'..='\u{2069}').contains(&c)
}

/// The helper of “Every answer” for an answer of `check_environment`: every finding has the
/// layer `environment` (F1), and every message keeps the rules of F4 and F5.
pub fn every_environment_answer(answer: &EnvironmentCheck, full_stop: FullStop) {
    for finding in &answer.findings {
        assert_eq!(
            finding.layer,
            CheckLayer::Environment,
            "a finding of check_environment has another layer: {finding:?}"
        );
    }
    every_message(&answer.findings, full_stop);
}

/// The helper of “Every answer” for the messages of findings (F4, F5): no message has more
/// than 303 characters; none holds a character that `B` replaces; each starts with a
/// lower-case letter; and none ends with a full stop unless it ends with `...`.
pub fn every_message(findings: &[CheckFinding], full_stop: FullStop) {
    for finding in findings {
        let message = finding.message.as_str();
        let chars = message.chars().count();
        assert!(
            chars <= 303,
            "a message has {chars} characters, more than 303: {message:?}"
        );
        assert!(
            !message.chars().any(is_replaced),
            "a message holds a control character or a format character that reorders text: \
             {message:?}"
        );
        assert!(
            message.chars().next().is_some_and(char::is_lowercase),
            "a message does not start with a lower-case letter: {message:?}"
        );
        if full_stop == FullStop::Refused {
            assert!(
                !message.ends_with('.') || message.ends_with("..."),
                "a message ends with a full stop: {message:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Expected values
// ---------------------------------------------------------------------------------------------

/// The `Display` texts of findings, in their order.
pub fn texts(findings: &[CheckFinding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// “No finding”: the list is empty.
pub fn assert_no_finding(what: &str, findings: &[CheckFinding]) {
    assert!(
        findings.is_empty(),
        "{what}: expected no finding, got {:?}",
        texts(findings)
    );
}

/// The one finding of a list that must have exactly one.
pub fn one_finding<'a>(what: &str, findings: &'a [CheckFinding]) -> &'a CheckFinding {
    match findings {
        [finding] => finding,
        _ => panic!("{what}: expected one finding, got {:?}", texts(findings)),
    }
}

/// “Causes” of the test cases: `<cause>` in an expected text stands for what the system
/// wrote, which is not compared. The text starts with what stands before `<cause>`, ends
/// with what stands after it, and is longer than the two together.
pub fn assert_with_cause(what: &str, text: &str, before: &str, after: &str) {
    assert!(
        text.starts_with(before),
        "{what}: the text {text:?} does not start with {before:?}"
    );
    assert!(
        text.ends_with(after),
        "{what}: the text {text:?} does not end with {after:?}"
    );
    assert!(
        text.chars().count() > before.chars().count() + after.chars().count(),
        "{what}: the text {text:?} has no cause between {before:?} and {after:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// A case that does not run
// ---------------------------------------------------------------------------------------------

/// Writes one line to standard error, directly to `std::io::stderr()`: the test runner holds
/// back what a passing test prints, and does not hold back this.
pub fn say(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// “A case that does not run” of the test cases, for the cases 31, 47 and 64, which need a
/// user whom permissions stop: a folder of the mode `0o000` in a temporary folder of its own
/// is listed.
///
/// The listing fails: `true`, and the case runs. The listing succeeds for the user id 0: the
/// mode is given back, the line `preflight_layers: case N did not run: the user is not
/// stopped by permissions` is written, and `false`: the case ends as passed, and its verdict
/// comes from a run as an ordinary user. The listing succeeds for any other user: the test
/// fails, because then the volume of the temporary folder does not keep modes, and a case
/// that passed over itself would hide that it never ran.
pub fn permissions_stop_this_user(case_number: u32) -> bool {
    let probe = match tempfile::tempdir() {
        Ok(probe) => probe,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let locked = probe.path().join("locked");
    if let Err(error) = fs::create_dir(&locked) {
        panic!("cannot create the folder {}: {error}", locked.display());
    }
    if let Err(error) = fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)) {
        panic!("cannot set the mode of {}: {error}", locked.display());
    }
    let listed = fs::read_dir(&locked).is_ok();
    if let Err(error) = fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)) {
        panic!("cannot give {} its mode back: {error}", locked.display());
    }
    if !listed {
        return true;
    }
    let uid = pero_platform::current_uid();
    if uid == 0 {
        say(&format!(
            "preflight_layers: case {case_number} did not run: the user is not stopped by \
             permissions"
        ));
        return false;
    }
    panic!(
        "case {case_number}: the folder {} of the mode 0o000 can be listed by the user id \
         {uid}, which is not 0: the volume of the temporary folder does not keep modes. The \
         acceptance tests of 220-preflight-layers need a temporary folder on a volume that \
         keeps them: point TMPDIR to a folder on a local volume",
        locked.display()
    );
}

// ---------------------------------------------------------------------------------------------
// Waiting
// ---------------------------------------------------------------------------------------------

/// “Waiting” of the test cases: runs the call in a new thread, which sends the result through
/// a `std::sync::mpsc` channel, and waits for it with `wait_for` of the harness, each poll
/// being one `try_recv`.
///
/// The thread is never joined: a function that opened a named pipe would wait for a writer
/// that never comes, and a join would wait with it. The watchdog of `wait_for` then ends the
/// test as a failure, and the waiting thread ends with the test process. A call that
/// panicked closes the channel, which fails the test at once.
pub fn on_a_thread<T: Send + 'static>(what: &str, call: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel::<T>();
    std::thread::spawn(move || {
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(call());
    });
    wait_for(what, || match receiver.try_recv() {
        Ok(result) => Some(result),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!("{what}: the thread ended without a result: the call panicked")
        }
    })
}

// ---------------------------------------------------------------------------------------------
// What is on the disk
// ---------------------------------------------------------------------------------------------

/// What case 100 records of one entry, without following links: its kind, its size, its mode
/// and its modification time in seconds and nanoseconds.
pub type Recorded = (&'static str, u64, u32, i64, i64);

/// Records every entry below a folder, without following links, by its path.
pub fn record(root: &str) -> BTreeMap<String, Recorded> {
    let mut entries = BTreeMap::new();
    record_into(root, &mut entries);
    entries
}

fn record_into(folder: &str, entries: &mut BTreeMap<String, Recorded>) {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) => panic!("cannot list {folder:?}: {error}"),
    };
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => panic!("cannot list {folder:?}: {error}"),
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            panic!("an entry of {folder:?} has the name {name:?}, which is not valid UTF-8");
        };
        let path = format!("{folder}/{name}");
        let about = match fs::symlink_metadata(&path) {
            Ok(about) => about,
            Err(error) => panic!("cannot ask about {path:?}: {error}"),
        };
        let kind = about.file_type();
        let kind = if kind.is_dir() {
            "folder"
        } else if kind.is_file() {
            "file"
        } else if kind.is_symlink() {
            "link"
        } else if kind.is_fifo() {
            "pipe"
        } else {
            "other"
        };
        entries.insert(
            path.clone(),
            (
                kind,
                about.size(),
                about.mode(),
                about.mtime(),
                about.mtime_nsec(),
            ),
        );
        if about.is_dir() {
            record_into(&path, entries);
        }
    }
}

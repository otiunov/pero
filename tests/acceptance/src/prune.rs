//! The sandbox of the one command that removes, `pero prune`, and the one way a test starts
//! it (task 233-ops-wire-prune: its specification, section 6, the statements WH1 to WH9 and
//! WG1 to WG3).
//!
//! A bare `pero prune` acts on the real data root of the account that runs it, `.pero/data`
//! in its home folder by the built-in default: it sweeps there, removes runs and logs by the
//! rules that are set, and on macOS trims `daemon.log` there. So a test never starts the
//! command itself. It builds a call with [`PruneSandbox::call`], and [`PruneCall::run`] looks
//! at what the paths of the call are before it starts anything: nothing below the temporary
//! folder of the sandbox is a link, every text of the call is a plain word or a path of that
//! folder, the environment of the process is cleared, and the call names the data root of
//! its mode inside the folder. A call that fails a check is never started.
//!
//! `PruneSandbox` is the sandbox of this one command and a part of the library: the rule of
//! the library, “start `pero` only through `Sandbox`”, speaks to the tests that use the
//! library, and the tests that start `pero prune` start it only through `PruneSandbox`. This
//! file is the one place of the acceptance crate that hands the word `prune` to a process.
//!
//! The rules for every test, of this task and of every later one (section 6, “Every test”):
//!
//! - WT1. A test starts `pero prune` only through [`PruneSandbox`]. What holds this, by the
//!   way a start could be tried:
//!   - through the harness (`Sandbox::pero`, `Sandbox::run`, `Sandbox::spawn_daemon_with`):
//!     refused by construction, whatever the command was built from (WG1, the module
//!     `child`);
//!   - through `PruneSandbox`: the seven checks of [`PruneCall::run`] (WH5);
//!   - by a unit test of the crate `pero`: the cleanup is not compiled into a test build of
//!     that crate, and a second caller of it fails a test of the target `ops_wire_prune` in
//!     every check;
//!   - by a `Command` that `Sandbox::command` built and that the test starts itself: not
//!     refused. It is held inside that sandbox by what `Sandbox::command` sets, a cleared
//!     environment without `HOME` and the three roots of the sandbox as variables; it stays
//!     forbidden by this rule and is found by reading;
//!   - by a `Command` that a test builds on a path of the binary and starts itself: it
//!     inherits the environment of the test. The library gives a test no function for that
//!     path: `pero_exe` is private to it (027-harness-exe-callers), so a test file that names
//!     the function does not compile. A path that a test takes from `Command::get_program`
//!     of a command that `Sandbox::command` built or from `std::env::current_exe()`, or
//!     that it writes out, is still there, and **no code refuses it**. It is forbidden by
//!     this rule and by the rule of the library, and it is found by reading;
//!   - by the command of a step of a workflow that a daemon of a test runs: the daemon builds
//!     the environment of a step and hands on nothing of its own, so such a step has no
//!     `HOME` and only the variables that the workflow names, and its daemon is the daemon of
//!     a `Sandbox`;
//!   - by a test of another crate that calls the cleanup of `pero-ops` in its own process:
//!     the settings have no default, so such a test names its data root itself, and the
//!     specification of 230 binds it with its OT1 to OT8;
//!   - by a person at a shell: nobody types a command line that hands the word `prune` as an
//!     argument to a `pero` binary, with whatever other arguments.
//! - WT2. Every case compares the whole standard output, the whole standard error and the
//!   exit code, and looks at the temporary folder through [`Pruned::unchanged`] or
//!   [`Pruned::changed`]; a result that is not looked at fails the test (WH9). A process that
//!   ignored the sandbox and cleaned another folder fails the case three times: the first
//!   line of its report names another data root, the entries that the case expects to go are
//!   still in the folder, or the error it writes names another path.
//! - WT3. Every case that expects a refusal of the product or a wrong usage starts from a
//!   data root that the rules of the call would change, so that a process that cleaned anyway
//!   is seen in the tree.
//!
//! The checks are a look at one moment, before the start. They hold a process inside the
//! folder only while nobody changes the folder between that look and the end of the process:
//! while a call runs, no thread and no process of the test creates, removes or replaces an
//! entry below the folder (WT6). No code holds that.
//!
//! Two words for the texts of a call, each compared as bytes. `TMP` is the canonical path of
//! the temporary folder of the sandbox.
//!
//! - A *plain word* is a text without the byte `/` that is not `.` and not `..`. The empty
//!   text is a plain word.
//! - A *path of the sandbox* is the text of `TMP`, followed one or more times by `/` and a
//!   part, where a part is not empty, is not `.` and not `..`, and holds no `/`. `TMP` itself
//!   is none, and neither is `TMP/`, `TMP/a/`, `TMP//a`, `TMP/./a` or `TMP/a/../b`.
//!
//! A failure of the helper is a panic that names what failed.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use pero_platform::TEST_CLOCK_ENV;
use tempfile::TempDir;

use crate::child::HeldChild;
use crate::clock::{TestClock, t0};
use crate::exe::pero_exe;
use crate::sandbox::Output;
use crate::state::tree;
use crate::wait::wait_for;

/// The word that makes a command line of `pero` the cleanup.
const WORD: &str = "prune";
/// The option that names the main configuration file, as an argument of its own.
const CONFIG: &str = "--config";
/// The same option with its value in one argument.
const CONFIG_WITH_VALUE: &str = "--config=";
/// The flag of the mode of a step.
const STEP: &str = "--step";
/// The variable that names the home folder.
const HOME_ENV: &str = "HOME";
/// The variable that names the main configuration file.
const CONFIG_ENV: &str = "PERO_CONFIG";
/// The variable that names the data root of the configuration.
const DATA_ROOT_ENV: &str = "PERO_DAEMON_DATA_ROOT";
/// The variable that names the data root of a step.
const STEP_DATA_ROOT_ENV: &str = "PERO_VAR_PRUNE_DATA_ROOT";

/// How the message of `PruneSandbox::new` begins for the user 0 (WH1).
const ROOT_USER: &str = "the sandbox of pero prune does not run as the user root";
/// How the message of every refused call begins (WH5).
const REFUSAL: &str = "the sandbox of pero prune refuses this call: ";
/// How the message of a result that nobody looked at begins (WH9).
const DROPPED: &str = "the result of a call of pero prune was dropped";

/// What `pero_acceptance::tree` gives: every entry below a folder by its name, with the bytes
/// of a file and `None` for anything else.
type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The proof that a call has passed the seven checks of WH5, and the key of the door
/// `HeldChild::spawn_checked` (WG3).
///
/// The field is private to this module, the type has no constructor and derives nothing, and
/// `PruneCall::checked` is the only code that makes a value. So no other module of the
/// library can make one, and no other module can go through that door.
pub(crate) struct Checked {
    _passed_the_seven_checks: (),
}

/// What a command of `pero prune` is (WG2): the file name of its program is `pero`, and the
/// first of its arguments that does not begin with `-` and is not the argument directly
/// behind an argument that is exactly `--config` is exactly `prune`.
///
/// The arguments are read in one walk from the left, in which an argument that is exactly
/// `--config` takes the next argument as its value, whatever that argument is.
pub(crate) fn is_cleanup(command: &Command) -> bool {
    if Path::new(command.get_program()).file_name() != Some(OsStr::new("pero")) {
        return false;
    }
    let mut arguments = command.get_args();
    while let Some(argument) = arguments.next() {
        let argument = argument.as_bytes();
        if argument == CONFIG.as_bytes() {
            // Its value, which is not looked at.
            arguments.next();
        } else if !argument.starts_with(b"-") {
            return argument == WORD.as_bytes();
        }
    }
    false
}

/// Whether the text is a plain word.
fn is_plain_word(text: &[u8]) -> bool {
    !text.contains(&b'/') && text != b"." && text != b".."
}

/// Whether the text is a path of the sandbox whose temporary folder has the path `root`.
fn is_sandbox_path(root: &[u8], text: &[u8]) -> bool {
    let Some(rest) = text.strip_prefix(root) else {
        return false;
    };
    let Some(parts) = rest.strip_prefix(b"/") else {
        return false;
    };
    parts
        .split(|byte| *byte == b'/')
        .all(|part| !part.is_empty() && part != b"." && part != b"..")
}

/// Whether the text holds `"`, `\` or a control character, so that it cannot stand in a basic
/// string of a TOML file as it is.
fn has_quote_backslash_or_control(text: &[u8]) -> bool {
    if text.contains(&b'"') || text.contains(&b'\\') {
        return true;
    }
    match std::str::from_utf8(text) {
        Ok(text) => text.chars().any(char::is_control),
        Err(_) => text.iter().any(u8::is_ascii_control),
    }
}

/// A text of a call, for a message.
fn shown(text: &[u8]) -> String {
    format!("{:?}", OsStr::from_bytes(text))
}

/// Whether the name is one that `write_config` takes: one or more of the characters `A` to
/// `Z`, `a` to `z`, `0` to `9`, `.`, `_` and `-`, the first of them a letter or a digit.
fn is_config_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// Whether the name is one that a pair of `env` may have (check `name`): one or more of the
/// characters `A` to `Z`, `0` to `9` and `_`, not beginning with a digit, and not the
/// variable of the test clock.
fn is_variable_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first().is_some_and(|byte| !byte.is_ascii_digit())
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_')
        && name != TEST_CLOCK_ENV
}

/// Check `link`: the first entry below the folder, at any depth, that is neither a folder
/// nor a regular file with exactly one name, with what it is. The walk uses
/// `symlink_metadata` and follows nothing; an entry that cannot be looked at is such an
/// entry. `None` when there is none.
fn entry_that_may_lead_out(root: &Path) -> Option<String> {
    match fs::symlink_metadata(root) {
        Ok(seen) if seen.file_type().is_dir() => {}
        Ok(_) => return Some(format!("{} is not a folder", root.display())),
        Err(error) => return Some(format!("cannot look at {}: {error}", root.display())),
    }
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) => {
                return Some(format!(
                    "cannot list the folder {}: {error}",
                    folder.display()
                ));
            }
        };
        let mut paths = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => paths.push(entry.path()),
                Err(error) => {
                    return Some(format!(
                        "cannot list the folder {}: {error}",
                        folder.display()
                    ));
                }
            }
        }
        // So that the same folder gives the same message.
        paths.sort();
        for path in paths {
            let seen = match fs::symlink_metadata(&path) {
                Ok(seen) => seen,
                Err(error) => {
                    return Some(format!("cannot look at {}: {error}", path.display()));
                }
            };
            let kind = seen.file_type();
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_symlink() {
                return Some(format!("{} is a symbolic link", path.display()));
            } else if !kind.is_file() {
                return Some(format!(
                    "{} is neither a folder nor a regular file",
                    path.display()
                ));
            } else if seen.nlink() != 1 {
                return Some(format!(
                    "{} is a regular file with {} names",
                    path.display(),
                    seen.nlink()
                ));
            }
        }
    }
    None
}

/// The names in which two trees differ: those that only one of them has, and those with
/// other content.
fn differing(one: &Tree, other: &Tree) -> Vec<String> {
    let names: BTreeSet<&String> = one.keys().chain(other.keys()).collect();
    names
        .into_iter()
        .filter(|name| one.get(*name) != other.get(*name))
        .cloned()
        .collect()
}

fn create_dir(path: &Path) {
    if let Err(error) = fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

fn create_output(path: &Path) -> File {
    match File::create(path) {
        Ok(file) => file,
        Err(error) => panic!("cannot create the output file {}: {error}", path.display()),
    }
}

fn read_output(path: &Path) -> String {
    match fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => panic!("cannot read the output file {}: {error}", path.display()),
    }
}

/// A temporary folder in which `pero prune` may run, and the one way a test starts it.
pub struct PruneSandbox {
    /// `TMP`.
    root: PathBuf,
    spaces_root: PathBuf,
    apps_root: PathBuf,
    data_root: PathBuf,
    home: PathBuf,
    /// `TMP/output`: where the output files of the processes go.
    outputs: PathBuf,
    clock: TestClock,
    /// The number of the next pair of output files.
    next_output: Cell<u32>,
    /// How many processes this sandbox has started.
    started: Cell<u32>,
    /// The path and the bytes of every file that `write_config` created.
    configs: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
    // Dropping it removes the folder, so it comes last.
    _folder: TempDir,
}

impl PruneSandbox {
    /// A new sandbox, in a temporary folder of its own. Panics, before it makes anything, when
    /// the effective user is 0.
    #[allow(
        clippy::new_without_default,
        reason = "section 6 of the specification of 233 gives the sandbox one constructor, `new`"
    )]
    pub fn new() -> PruneSandbox {
        // The one place that asks for the user (WH1), before anything is made.
        PruneSandbox::for_user(pero_platform::current_uid())
    }

    /// `new` for this effective user. It panics for the user 0 before it makes anything.
    fn for_user(user: u32) -> PruneSandbox {
        if user == 0 {
            panic!(
                "{ROOT_USER}: the command removes files, and every test that starts it fails \
                 for this user at its start"
            );
        }

        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => {
                panic!("cannot create the temporary folder of the sandbox of pero prune: {error}")
            }
        };
        let root = match folder.path().canonicalize() {
            Ok(root) => root,
            Err(error) => panic!(
                "cannot resolve the temporary folder {}: {error}",
                folder.path().display()
            ),
        };
        // `write_config` writes the path into basic strings of a TOML file.
        let fits = root
            .to_str()
            .is_some_and(|text| !has_quote_backslash_or_control(text.as_bytes()));
        if !fits {
            panic!(
                "the path {root:?} of the temporary folder of the sandbox of pero prune is not \
                 UTF-8, or holds '\"', '\\' or a control character"
            );
        }

        let spaces_root = root.join("spaces");
        let apps_root = root.join("apps");
        let outputs = root.join("output");
        let home = root.join("home");
        create_dir(&spaces_root);
        create_dir(&apps_root);
        create_dir(&outputs);
        create_dir(&home);
        let keep = home.join("keep");
        if let Err(error) = fs::write(&keep, b"keep\n") {
            panic!("cannot write the file {}: {error}", keep.display());
        }
        let clock = TestClock::create(root.join("clock"), t0());

        PruneSandbox {
            spaces_root,
            apps_root,
            // Nothing is there until a test makes it.
            data_root: root.join("data"),
            home,
            outputs,
            clock,
            next_output: Cell::new(0),
            started: Cell::new(0),
            configs: RefCell::new(BTreeMap::new()),
            root,
            _folder: folder,
        }
    }

    /// `TMP`: the canonical path of the temporary folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `TMP/spaces`: an empty folder.
    pub fn spaces_root(&self) -> &Path {
        &self.spaces_root
    }

    /// `TMP/apps`: an empty folder.
    pub fn apps_root(&self) -> &Path {
        &self.apps_root
    }

    /// `TMP/data`: nothing is there until a test makes it.
    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    /// `TMP/home`: a folder that holds the file `keep` with the bytes `keep\n`.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// The test clock file `TMP/clock`, at `pero_acceptance::t0()`.
    pub fn clock(&self) -> &TestClock {
        &self.clock
    }

    /// `TMP/<relative>`. Panics unless that is a path of the sandbox.
    pub fn below(&self, relative: &str) -> PathBuf {
        let mut text = self.root_bytes().to_vec();
        text.push(b'/');
        text.extend_from_slice(relative.as_bytes());
        if !is_sandbox_path(self.root_bytes(), &text)
            || has_quote_backslash_or_control(relative.as_bytes())
        {
            panic!(
                "{relative:?} below {} is not a path of the sandbox of pero prune, or it holds \
                 '\"', '\\' or a control character",
                self.root.display()
            );
        }
        PathBuf::from(OsString::from_vec(text))
    }

    /// Creates the configuration file `TMP/<name>`, whose three roots lie in `TMP`, and
    /// returns its path. A call may name no other configuration file.
    pub fn write_config(&self, name: &str, data_root: &Path, lines: &str) -> PathBuf {
        if !is_config_name(name) {
            panic!(
                "the name {name:?} of a configuration file of the sandbox of pero prune is not \
                 one or more of the characters A to Z, a to z, 0 to 9, '.', '_' and '-', the \
                 first of them a letter or a digit"
            );
        }
        let data_root = data_root.as_os_str().as_bytes();
        if !is_sandbox_path(self.root_bytes(), data_root)
            || has_quote_backslash_or_control(data_root)
        {
            panic!(
                "the data root {} of the configuration file {name:?} is not a path of the \
                 sandbox of pero prune below {}, or it holds '\"', '\\' or a control character",
                shown(data_root),
                self.root.display()
            );
        }
        if lines.contains('/') || lines.contains('\\') {
            panic!(
                "the lines {lines:?} of the configuration file {name:?} of the sandbox of pero \
                 prune hold '/' or '\\': the three roots are the only paths of such a file"
            );
        }

        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"spaces_root = \"");
        bytes.extend_from_slice(self.spaces_root.as_os_str().as_bytes());
        bytes.extend_from_slice(b"\"\napps_root = \"");
        bytes.extend_from_slice(self.apps_root.as_os_str().as_bytes());
        bytes.extend_from_slice(b"\"\ndata_root = \"");
        bytes.extend_from_slice(data_root);
        bytes.extend_from_slice(b"\"\n");
        bytes.extend_from_slice(lines.as_bytes());

        // As a new file: never through a link and never over an entry.
        let path = self.root.join(name);
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) => panic!(
                "cannot create the configuration file {} as a new file: {error}",
                path.display()
            ),
        };
        if let Err(error) = file.write_all(&bytes) {
            panic!(
                "cannot write the configuration file {}: {error}",
                path.display()
            );
        }
        self.configs.borrow_mut().insert(path.clone(), bytes);
        path
    }

    /// A call of `pero prune`, not started.
    pub fn call(&self) -> PruneCall<'_> {
        PruneCall {
            sandbox: self,
            front: Vec::new(),
            behind: Vec::new(),
            pairs: Vec::new(),
            without_home: false,
            clock_file: None,
            closed_stdout: false,
        }
    }

    /// How many processes this sandbox has started.
    pub fn started(&self) -> u32 {
        self.started.get()
    }

    /// The text of `TMP`, as bytes.
    fn root_bytes(&self) -> &[u8] {
        self.root.as_os_str().as_bytes()
    }

    /// `pero_acceptance::tree(TMP)` without `output` and what lies below it (WH6).
    fn tree(&self) -> Tree {
        let mut tree = tree(&self.root);
        tree.retain(|name, _| name != "output" && !name.starts_with("output/"));
        tree
    }
}

/// One call: `pero <front…> prune <behind…>`.
#[must_use]
pub struct PruneCall<'a> {
    sandbox: &'a PruneSandbox,
    front: Vec<String>,
    behind: Vec<String>,
    /// The pairs of `env`, in the order they were given.
    pairs: Vec<(String, OsString)>,
    without_home: bool,
    clock_file: Option<PathBuf>,
    closed_stdout: bool,
}

impl PruneCall<'_> {
    /// Adds arguments in front of the word `prune`: the option `--config` and the help.
    pub fn front(mut self, args: &[&str]) -> Self {
        self.front.extend(args.iter().map(|arg| (*arg).to_owned()));
        self
    }

    /// Adds arguments behind the word `prune`.
    pub fn behind(mut self, args: &[&str]) -> Self {
        self.behind.extend(args.iter().map(|arg| (*arg).to_owned()));
        self
    }

    /// Sets a variable of the process. A later value of a name replaces an earlier one.
    pub fn env(mut self, name: &str, value: impl AsRef<OsStr>) -> Self {
        self.pairs
            .push((name.to_owned(), value.as_ref().to_os_string()));
        self
    }

    /// Leaves `HOME` out of the environment.
    pub fn without_home(mut self) -> Self {
        self.without_home = true;
        self
    }

    /// Names another test clock file than `TMP/clock`.
    pub fn clock_file(mut self, path: &Path) -> Self {
        self.clock_file = Some(path.to_path_buf());
        self
    }

    /// Gives the process a standard output that refuses every write.
    pub fn closed_stdout(mut self) -> Self {
        self.closed_stdout = true;
        self
    }

    /// Checks the call, starts the process, waits for its end.
    pub fn run(self) -> Pruned {
        // The seven checks, before anything is started and before the binary is asked for.
        let checked = match self.checked() {
            Ok(checked) => checked,
            Err(refusal) => panic!("{refusal}"),
        };
        let sandbox = self.sandbox;
        let before = sandbox.tree();

        let number = sandbox.next_output.get();
        sandbox.next_output.set(number + 1);
        let stdout = sandbox.outputs.join(format!("{number}.stdout"));
        let stderr = sandbox.outputs.join(format!("{number}.stderr"));

        // The one place of the acceptance crate that hands the word `prune` to a process.
        let mut command = Command::new(pero_exe());
        command.args(&self.front).arg(WORD).args(&self.behind);
        self.give_environment(&mut command);
        if self.closed_stdout {
            // The writing end of a pipe whose reading end is closed before the start.
            let (reader, writer) = match std::io::pipe() {
                Ok(ends) => ends,
                Err(error) => panic!("cannot make a pipe for a closed standard output: {error}"),
            };
            drop(reader);
            command.stdout(writer);
        } else {
            command.stdout(create_output(&stdout));
        }
        command.stderr(create_output(&stderr));

        let call = format!(
            "{command:?} in {}, with the variables {:?}",
            sandbox.root.display(),
            self.variables()
        );
        let what = format!("{command:?} to end");
        let mut child = HeldChild::spawn_checked(&mut command, &checked);
        sandbox.started.set(sandbox.started.get() + 1);

        // Each poll is one `try_wait`. The watchdog of `wait_for` is a panic: it is caught
        // here only to end the child, which is still held, and then goes on.
        let waited = catch_unwind(AssertUnwindSafe(|| {
            wait_for(&what, || child.collect_if_ended())
        }));
        let code = match waited {
            Ok(code) => code,
            Err(panic) => {
                child.kill_and_collect();
                resume_unwind(panic)
            }
        };
        let output = Output {
            code,
            stdout: if self.closed_stdout {
                String::new()
            } else {
                read_output(&stdout)
            },
            stderr: read_output(&stderr),
        };
        let after = sandbox.tree();

        // For a person who reads the test with `--nocapture` (WH7).
        eprintln!(
            "PruneSandbox: started {call}\nPruneSandbox: the exit code: {:?}\nPruneSandbox: the \
             standard output:\n{}\nPruneSandbox: the standard error:\n{}",
            output.code, output.stdout, output.stderr
        );

        Pruned {
            root: sandbox.root.clone(),
            call,
            before,
            after,
            output: Some(output),
        }
    }

    /// The environment of the process (WH4), each name once: `HOME` with `TMP/home`, unless
    /// `without_home` was called; the variable of the test clock with `TMP/clock`, or with
    /// the path of `clock_file`; and the pairs of `env`, each name with the last value given,
    /// a pair named `HOME` in the place of the value of the helper.
    fn variables(&self) -> Vec<(OsString, OsString)> {
        let mut variables: Vec<(OsString, OsString)> = Vec::new();
        if !self.without_home {
            variables.push((
                OsString::from(HOME_ENV),
                self.sandbox.home.clone().into_os_string(),
            ));
        }
        let clock = match &self.clock_file {
            Some(path) => path.clone(),
            None => self.sandbox.clock.path().to_path_buf(),
        };
        variables.push((OsString::from(TEST_CLOCK_ENV), clock.into_os_string()));
        for (name, value) in &self.pairs {
            match variables
                .iter_mut()
                .find(|(known, _)| known.as_os_str() == OsStr::new(name))
            {
                Some((_, known)) => *known = value.clone(),
                None => variables.push((OsString::from(name), value.clone())),
            }
        }
        variables
    }

    /// The one function that gives a command the environment of a call (WH4). It clears the
    /// environment and then sets exactly the variables of the call, so nothing of the
    /// environment of the test reaches the process; it never takes a variable away from a
    /// command, it only does not set one after the clear. It also sets the working directory
    /// to `TMP` and the standard input to `/dev/null`.
    fn give_environment(&self, command: &mut Command) {
        command.env_clear();
        for (name, value) in self.variables() {
            command.env(name, value);
        }
        command.current_dir(&self.sandbox.root).stdin(Stdio::null());
    }

    /// The value of the variable in the environment of the call.
    fn value_of<'v>(variables: &'v [(OsString, OsString)], name: &str) -> Option<&'v [u8]> {
        variables
            .iter()
            .find(|(known, _)| known.as_os_str() == OsStr::new(name))
            .map(|(_, value)| value.as_bytes())
    }

    /// The configuration files that the call names (check `config`): with the argument behind
    /// an argument that is exactly `--config`, with what follows `--config=` in an argument,
    /// and with the value of `PERO_CONFIG`. An empty text names nothing, and a plain word is
    /// read below `TMP`, where the process reads it.
    fn named_files(&self, variables: &[(OsString, OsString)]) -> Vec<PathBuf> {
        let mut texts: Vec<&[u8]> = Vec::new();
        for arguments in [&self.front, &self.behind] {
            let mut arguments = arguments.iter();
            while let Some(argument) = arguments.next() {
                if argument == CONFIG {
                    if let Some(value) = arguments.next() {
                        texts.push(value.as_bytes());
                    }
                } else if let Some(value) = argument.strip_prefix(CONFIG_WITH_VALUE) {
                    texts.push(value.as_bytes());
                }
            }
        }
        if let Some(value) = PruneCall::value_of(variables, CONFIG_ENV) {
            texts.push(value);
        }
        texts
            .into_iter()
            .filter(|text| !text.is_empty())
            .map(|text| {
                if text.contains(&b'/') {
                    PathBuf::from(OsStr::from_bytes(text))
                } else {
                    self.sandbox.root.join(OsStr::from_bytes(text))
                }
            })
            .collect()
    }

    /// The seven checks of WH5, in their order, each on bytes. The first check that fails
    /// gives the message of the refusal: its beginning, the word of the check, `: `, and what
    /// was found. This function is the only code that makes a `Checked`.
    fn checked(&self) -> Result<Checked, String> {
        let refuse = |word: &str, found: String| Err(format!("{REFUSAL}{word}: {found}"));
        let root = self.sandbox.root_bytes();
        let variables = self.variables();

        // 1. `link`: every entry below `TMP`, at every depth, is a folder, or a regular file
        // with exactly one name.
        if let Some(found) = entry_that_may_lead_out(&self.sandbox.root) {
            return refuse("link", found);
        }

        // 2. `front`: in front of the word only `--config` with its value, `--config=…`,
        // `--help` and `help`. One walk from the left, in which an argument that is exactly
        // `--config` takes the next argument as its value, whatever that argument is.
        let mut front = self.front.iter();
        while let Some(argument) = front.next() {
            if argument == CONFIG {
                if front.next().is_none() {
                    return refuse(
                        "front",
                        "the option --config ends the arguments in front of the word, so the \
                         word would be its value and the command the first argument behind it"
                            .to_owned(),
                    );
                }
            } else if !(argument.starts_with(CONFIG_WITH_VALUE)
                || argument == "--help"
                || argument == "help")
            {
                return refuse(
                    "front",
                    format!(
                        "the argument {argument:?} in front of the word is none of --config \
                         with its value, --config=<FILE>, --help and help"
                    ),
                );
            }
        }

        // 3. `text`: every argument and every value of a variable is a plain word or a path
        // of the sandbox; of an argument that begins with `--config=`, the text behind the
        // `=` is. The path of `clock_file` is a path of the sandbox.
        let fits = |text: &[u8]| is_plain_word(text) || is_sandbox_path(root, text);
        for argument in self.front.iter().chain(&self.behind) {
            let text = argument
                .strip_prefix(CONFIG_WITH_VALUE)
                .unwrap_or(argument)
                .as_bytes();
            if !fits(text) {
                return refuse(
                    "text",
                    format!(
                        "the argument {argument:?} holds {}, which is neither a plain word nor \
                         a path of the sandbox",
                        shown(text)
                    ),
                );
            }
        }
        for (name, value) in &variables {
            if !fits(value.as_bytes()) {
                return refuse(
                    "text",
                    format!(
                        "the value {value:?} of the variable {name:?} is neither a plain word \
                         nor a path of the sandbox"
                    ),
                );
            }
        }
        if let Some(path) = &self.clock_file
            && !is_sandbox_path(root, path.as_os_str().as_bytes())
        {
            return refuse(
                "text",
                format!("the test clock file {path:?} is not a path of the sandbox"),
            );
        }

        // 4. `name`: the name of every pair of `env`.
        for (name, _) in &self.pairs {
            if !is_variable_name(name) {
                return refuse(
                    "name",
                    format!(
                        "the name {name:?} of a variable is not one or more of the characters \
                         A to Z, 0 to 9 and '_' that does not begin with a digit, or it is \
                         {TEST_CLOCK_ENV}"
                    ),
                );
            }
        }

        // 5. `home`: the value of `HOME` is a path of the sandbox, and `HOME` is absent only
        // through `without_home`.
        let sets_home = self.pairs.iter().any(|(name, _)| name == HOME_ENV);
        if self.without_home && sets_home {
            return refuse(
                "home",
                "the call leaves HOME out with without_home and sets it with a pair".to_owned(),
            );
        }
        let home = PruneCall::value_of(&variables, HOME_ENV);
        match home {
            Some(home) if !is_sandbox_path(root, home) => {
                return refuse(
                    "home",
                    format!(
                        "the value {} of HOME is not a path of the sandbox",
                        shown(home)
                    ),
                );
            }
            Some(_) => {}
            None if !self.without_home => {
                return refuse(
                    "home",
                    "HOME is absent, and without_home was not called".to_owned(),
                );
            }
            None => {}
        }

        // 6. `root`: the call names the data root of its mode inside the sandbox.
        let files = self.named_files(&variables);
        let in_sandbox = |name: &str| {
            PruneCall::value_of(&variables, name).is_some_and(|value| is_sandbox_path(root, value))
        };
        let of_configuration = in_sandbox(DATA_ROOT_ENV)
            || files.iter().any(|file| fs::symlink_metadata(file).is_ok());
        if self.behind.iter().any(|argument| argument == STEP) {
            if !(in_sandbox(STEP_DATA_ROOT_ENV) || (home.is_some() && of_configuration)) {
                return refuse(
                    "root",
                    format!(
                        "a call with --step must have the variable {STEP_DATA_ROOT_ENV} with a \
                         path of the sandbox; with HOME in its environment it may name a data \
                         root of the configuration in its place, with the variable \
                         {DATA_ROOT_ENV} or with a configuration file that exists"
                    ),
                );
            }
        } else if !of_configuration {
            return refuse(
                "root",
                format!(
                    "a call without --step must name a data root of the configuration: the \
                     variable {DATA_ROOT_ENV} with a path of the sandbox, or a configuration \
                     file that exists"
                ),
            );
        }

        // 7. `config`: every configuration file that the call names is a regular file that
        // `write_config` of this sandbox created and that still holds the bytes it wrote, or
        // nothing is at its path.
        for file in &files {
            let seen = match fs::symlink_metadata(file) {
                Ok(seen) => seen,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => {
                    return refuse(
                        "config",
                        format!(
                            "cannot look at the configuration file {}: {error}",
                            file.display()
                        ),
                    );
                }
            };
            let configs = self.sandbox.configs.borrow();
            let Some(written) = configs.get(file) else {
                return refuse(
                    "config",
                    format!(
                        "{} is not a file that write_config of this sandbox created",
                        file.display()
                    ),
                );
            };
            if !seen.file_type().is_file() {
                return refuse(
                    "config",
                    format!(
                        "the configuration file {} is no regular file any more",
                        file.display()
                    ),
                );
            }
            match fs::read(file) {
                Ok(bytes) if bytes == *written => {}
                Ok(_) => {
                    return refuse(
                        "config",
                        format!(
                            "the configuration file {} no longer holds the bytes that \
                             write_config wrote",
                            file.display()
                        ),
                    );
                }
                Err(error) => {
                    return refuse(
                        "config",
                        format!(
                            "cannot read the configuration file {}: {error}",
                            file.display()
                        ),
                    );
                }
            }
        }

        Ok(Checked {
            _passed_the_seven_checks: (),
        })
    }
}

/// What a call left behind. The output is reached only through a look at the folder.
#[must_use]
pub struct Pruned {
    /// `TMP`.
    root: PathBuf,
    /// What was started, for a message.
    call: String,
    /// The tree of `TMP`, without `output`, before the start and after the end.
    before: Tree,
    after: Tree,
    /// The output, until `unchanged` or `changed` takes it.
    output: Option<Output>,
}

impl Pruned {
    /// Asserts that nothing below `TMP` changed, and gives the output.
    pub fn unchanged(mut self) -> Output {
        let output = self.looked_at();
        let differences = differing(&self.before, &self.after);
        if !differences.is_empty() {
            panic!(
                "the call {} changed these entries below {}: {differences:?}; its output: \
                 {output:?}",
                self.call,
                self.root.display()
            );
        }
        output
    }

    /// Asserts that exactly the entries `gone`, each with everything below it, are gone,
    /// that every path of `rewritten` is a file before and after, and that everything
    /// else below `TMP` is as before. Gives the output.
    pub fn changed(mut self, gone: &[&Path], rewritten: &[&Path]) -> Output {
        let output = self.looked_at();
        let mut expected = self.before.clone();
        for path in gone {
            let name = self.entry_before(path, &output);
            let below = format!("{name}/");
            expected.retain(|entry, _| *entry != name && !entry.starts_with(&below));
        }
        for path in rewritten {
            let name = self.entry_before(path, &output);
            match (expected.get(&name), self.after.get(&name)) {
                (Some(Some(_)), Some(Some(bytes))) => {
                    expected.insert(name, Some(bytes.clone()));
                }
                _ => panic!(
                    "{} is not a file before and after the call {}, or it lies below an entry \
                     that is to be gone; the output of the call: {output:?}",
                    path.display(),
                    self.call
                ),
            }
        }
        let differences = differing(&expected, &self.after);
        if !differences.is_empty() {
            panic!(
                "after the call {}, with {gone:?} gone and {rewritten:?} rewritten, these \
                 entries below {} are not as expected: {differences:?}; its output: {output:?}",
                self.call,
                self.root.display()
            );
        }
        output
    }

    /// Takes the output: from here on the result counts as looked at.
    fn looked_at(&mut self) -> Output {
        match self.output.take() {
            Some(output) => output,
            None => panic!("the result of the call {} has no output", self.call),
        }
    }

    /// The name, in the tree taken before the call, of the entry at the path. Panics when the
    /// path is not a path of the sandbox or is no entry of that tree.
    fn entry_before(&self, path: &Path, output: &Output) -> String {
        let root = self.root.as_os_str().as_bytes();
        let text = path.as_os_str().as_bytes();
        if !is_sandbox_path(root, text) {
            panic!(
                "{} is not a path of the sandbox below {}; the output of the call {}: \
                 {output:?}",
                path.display(),
                self.root.display(),
                self.call
            );
        }
        // The names of `tree`: the parts of the path below the folder, joined with `/`.
        let name = text[root.len() + 1..]
            .split(|byte| *byte == b'/')
            .map(|part| String::from_utf8_lossy(part).into_owned())
            .collect::<Vec<_>>()
            .join("/");
        if !self.before.contains_key(&name) {
            panic!(
                "{} is no entry of the tree taken before the call {}; its output: {output:?}",
                path.display(),
                self.call
            );
        }
        name
    }
}

/// A result that is dropped before `unchanged` or `changed` was called fails its test (WH9),
/// unless its thread is panicking already.
impl Drop for Pruned {
    fn drop(&mut self) {
        if self.output.is_some() && !std::thread::panicking() {
            panic!(
                "{DROPPED} before unchanged or changed looked at the folder: {}",
                self.call
            );
        }
    }
}

#[cfg(test)]
mod tests {
    //! Test cases 69 to 73 of task 233-ops-wire-prune: what a test of a target cannot reach,
    //! the private functions of the helper and `HeldChild`. No test here starts `pero`: the
    //! commands of the cases 71 and 72 are never started but through `HeldChild::spawn` at a
    //! path where nothing is, and those of case 73 are refused before a start.

    use std::any::Any;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::Path;
    use std::process::Command;

    use super::{PruneCall, PruneSandbox, is_cleanup};
    use crate::child::HeldChild;
    use crate::clock::t0;
    use crate::sandbox::Sandbox;
    use crate::state::tree;

    /// How the refusal of the harness begins (WG1). Written out here, so that a changed text
    /// in `child.rs` is noticed.
    const HARNESS_REFUSES: &str = "the harness starts pero prune only through PruneSandbox: ";

    /// The message of a panic that was caught.
    fn message(panic: Box<dyn Any + Send>) -> String {
        if let Some(text) = panic.downcast_ref::<String>() {
            text.clone()
        } else if let Some(text) = panic.downcast_ref::<&str>() {
            (*text).to_owned()
        } else {
            panic!("the panic carries no text")
        }
    }

    /// Runs the work, which must panic, and gives the message of its panic.
    fn panics(what: &str, work: impl FnOnce()) -> String {
        match catch_unwind(AssertUnwindSafe(work)) {
            Ok(()) => panic!("{what} did not panic"),
            Err(panic) => message(panic),
        }
    }

    #[test]
    fn case_69_new_refuses_the_user_root_and_makes_a_sandbox_for_another_user() {
        let user = pero_platform::current_uid();
        assert_ne!(
            user, 0,
            "this case does not run as the user root: it fails at its start"
        );

        let refused = panics("the sandbox for the user 0", || {
            let _sandbox = PruneSandbox::for_user(0);
        });
        assert!(
            refused.starts_with("the sandbox of pero prune does not run as the user root"),
            "{refused}"
        );

        // With the user of the test: a sandbox, as `new` gives it.
        let s = PruneSandbox::for_user(user);
        let tmp = s.root().to_path_buf();
        assert!(tmp.is_absolute());
        assert_eq!(tmp.canonicalize().unwrap(), tmp);
        assert_eq!(s.spaces_root(), tmp.join("spaces"));
        assert_eq!(s.apps_root(), tmp.join("apps"));
        assert_eq!(s.data_root(), tmp.join("data"));
        assert_eq!(s.home(), tmp.join("home"));
        assert_eq!(s.clock().path(), tmp.join("clock"));
        assert_eq!(s.clock().now(), t0());
        assert_eq!(s.started(), 0);
        let mut found = tree(&tmp);
        assert!(found.remove("clock").is_some_and(|clock| clock.is_some()));
        let expected = [
            ("apps".to_owned(), None),
            ("home".to_owned(), None),
            ("home/keep".to_owned(), Some(b"keep\n".to_vec())),
            ("output".to_owned(), None),
            ("spaces".to_owned(), None),
        ];
        assert_eq!(found, expected.into_iter().collect());
        for folder in ["apps", "home", "output", "spaces"] {
            assert!(
                std::fs::symlink_metadata(tmp.join(folder))
                    .unwrap()
                    .file_type()
                    .is_dir(),
                "{folder}"
            );
        }
    }

    /// What the program prints when it is run with the environment of the call.
    fn printed(call: &PruneCall<'_>, program: &str) -> Vec<u8> {
        let mut command = Command::new(program);
        call.give_environment(&mut command);
        let output = match command.output() {
            Ok(output) => output,
            Err(error) => panic!("cannot run {program}: {error}"),
        };
        assert!(
            output.status.success(),
            "{program} ended with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    /// The lines of what `/usr/bin/env` printed, as bytes, sorted.
    fn lines(printed: &[u8]) -> Vec<Vec<u8>> {
        let Some(body) = printed.strip_suffix(b"\n") else {
            assert!(
                printed.is_empty(),
                "the output does not end with a line feed"
            );
            return Vec::new();
        };
        let mut lines: Vec<Vec<u8>> = body
            .split(|byte| *byte == b'\n')
            .map(<[u8]>::to_vec)
            .collect();
        lines.sort();
        lines
    }

    /// The line `<name>=<value>`, as bytes.
    fn line(name: &str, value: &[u8]) -> Vec<u8> {
        let mut line = name.as_bytes().to_vec();
        line.push(b'=');
        line.extend_from_slice(value);
        line
    }

    fn bytes(path: &Path) -> Vec<u8> {
        path.as_os_str().as_encoded_bytes().to_vec()
    }

    #[test]
    fn case_70_the_environment_of_a_call_is_cleared_and_set_and_its_folder_is_the_sandbox() {
        let known = ["HOME", "PERO_TEST_CLOCK", "PERO_JUNK", "A"];
        let has_own = std::env::vars_os()
            .any(|(name, _)| !known.iter().any(|known| name.as_os_str() == *known));
        assert!(
            has_own,
            "the test process has no variable but HOME, PERO_TEST_CLOCK, PERO_JUNK and A: \
             without one this case cannot show that the environment is cleared, and it fails"
        );

        let s = PruneSandbox::new();
        let tmp = s.root().to_path_buf();
        let root = s.data_root().to_path_buf();
        let other = s.below("other");
        let clock = line("PERO_TEST_CLOCK", &bytes(&tmp.join("clock")));
        let junk = OsString::from_vec(vec![0x61, 0xFF]);
        let mut here = bytes(&tmp);
        here.push(b'\n');

        // (a)
        let call = s.call();
        let mut expected = vec![line("HOME", &bytes(&tmp.join("home"))), clock.clone()];
        expected.sort();
        assert_eq!(lines(&printed(&call, "/usr/bin/env")), expected);
        assert_eq!(printed(&call, "/bin/pwd"), here);

        // (b): no `HOME`, whatever the test process has.
        let call = s.call().without_home().env("PERO_DAEMON_DATA_ROOT", &root);
        let mut expected = vec![line("PERO_DAEMON_DATA_ROOT", &bytes(&root)), clock.clone()];
        expected.sort();
        assert_eq!(lines(&printed(&call, "/usr/bin/env")), expected);
        assert_eq!(printed(&call, "/bin/pwd"), here);

        // (c)
        let call = s
            .call()
            .env("HOME", &other)
            .env("PERO_JUNK", &junk)
            .env("A", "1")
            .env("A", "2");
        let mut expected = vec![
            line("A", b"2"),
            line("HOME", &bytes(&other)),
            line("PERO_JUNK", &[0x61, 0xFF]),
            clock,
        ];
        expected.sort();
        assert_eq!(lines(&printed(&call, "/usr/bin/env")), expected);
        assert_eq!(printed(&call, "/bin/pwd"), here);

        assert_eq!(s.started(), 0);
    }

    /// A command of the program with these arguments, not started.
    fn command(program: impl AsRef<std::ffi::OsStr>, arguments: &[&str]) -> Command {
        let mut command = Command::new(program);
        command.args(arguments);
        command
    }

    #[test]
    fn case_71_is_cleanup_looks_at_the_program_and_at_the_command_word() {
        let cleanups: [(&str, &[&str]); 8] = [
            ("/t/pero", &["prune"]),
            ("/t/pero", &["prune", "--help"]),
            ("/t/pero", &["--config", "f", "prune"]),
            ("/t/pero", &["--config=f", "prune", "--step"]),
            ("/t/pero", &["--config", "prune", "prune"]),
            ("/t/pero", &["--help", "prune"]),
            ("/t/pero", &["-x", "prune"]),
            ("pero", &["prune"]),
        ];
        for (program, arguments) in cleanups {
            assert!(
                is_cleanup(&command(program, arguments)),
                "{program} {arguments:?}"
            );
        }

        let others: [(&str, &[&str]); 8] = [
            ("/t/pero", &["--config", "prune"]),
            ("/t/pero", &["run", "system", "prune"]),
            ("/t/pero", &["help", "prune"]),
            ("/t/pero", &["daemon"]),
            ("/t/pero", &[]),
            ("/t/pero", &["--config", "f"]),
            ("/bin/sh", &["prune"]),
            ("/usr/bin/env", &["prune"]),
        ];
        for (program, arguments) in others {
            assert!(
                !is_cleanup(&command(program, arguments)),
                "{program} {arguments:?}"
            );
        }
    }

    #[test]
    fn case_72_spawn_refuses_a_command_of_the_cleanup_before_it_starts_anything() {
        let d = tempfile::tempdir().unwrap();
        // Nothing is at `D/pero`, so nothing can be started: a command that passes the
        // refusal ends in the panic of a start that failed.
        let program = d.path().join("pero");
        assert!(std::fs::symlink_metadata(&program).is_err());

        let refused: [&[&str]; 3] = [
            &["prune"],
            &["--config", "f", "prune"],
            &["prune", "--help"],
        ];
        for arguments in refused {
            let text = panics(&format!("the start of pero {arguments:?}"), || {
                let _child = HeldChild::spawn(&mut command(&program, arguments));
            });
            assert!(text.starts_with(HARNESS_REFUSES), "{arguments:?}: {text}");
        }

        let passed: [&[&str]; 3] = [
            &["run", "system", "prune"],
            &["--config", "prune"],
            &["help", "prune"],
        ];
        for arguments in passed {
            let text = panics(&format!("the start of pero {arguments:?}"), || {
                let _child = HeldChild::spawn(&mut command(&program, arguments));
            });
            assert!(text.starts_with("cannot start "), "{arguments:?}: {text}");
        }
    }

    #[test]
    fn case_73_the_harness_starts_the_cleanup_for_no_test() {
        let sb = Sandbox::new();

        // Every command carries `--help`, so a harness that had lost the refusal would print
        // a help and remove nothing.
        let text = panics("Sandbox::pero", || {
            let _output = sb.pero(&["prune", "--help"]);
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");

        let text = panics("Sandbox::run", || {
            let _output = sb.run(sb.command(&["--config", "x", "prune", "--help"]));
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");

        let text = panics("Sandbox::spawn_daemon_with", || {
            let _daemon = sb.spawn_daemon_with(sb.command(&["prune", "--help"]));
        });
        assert!(text.starts_with(HARNESS_REFUSES), "{text}");
    }
}

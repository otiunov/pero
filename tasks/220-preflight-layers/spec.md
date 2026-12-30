# 220-preflight-layers: specification

Design iteration 2. What changed since iteration 1, with the numbers of the statements, messages and cases, is in `notes.md`, section “Design 2”.

## 1. Scope

Board line: part “Preflight and apply”, crate `pero-preflight`, today an empty crate. “Layers 2 and 3 of `pero check`: secrets, variables, pools, working directories, programs in PATH, schema files, probes.” It depends on 101, 112, 121, 132, 134, 140 and 016, all merged. 221 (`pero apply`) and 222 (the gate on reload) follow in the same crate and call what this task builds.

This task is split (section 12). It keeps the part that 221 and 222 need:

- **Layer 2, the environment**, as one function over values: for one workflow and one space it reports every secret, variable and pool that the space does not have, every working directory that names no folder, every program that is not found, every schema file that is not there and every path of a result check that is not a relative path, and it gives every command with the folder it resolved to.
- **The report of layers 1 and 2** for the bytes of one workflow file, as the `CheckReport` of 016: layer 1 through `pero_workflow::check_bytes`, layer 2 only when layer 1 found nothing.
- **The decisions for layer 3**, the probe (section 8). They are the starting point of the task that builds it, 223.

Out of scope:

- Running a probe, and everything a probe needs: 223 (section 12). Nothing in this task starts a process.
- A place in the data root for a command that is not part of a run, which the probe of a check and the default failed notification of the gate both need: a state store task, 117 (section 12).
- `pero apply`, the version, the accepted copy, the audit record: 221.
- The reload, the periodic check, the check that several files name one workflow (016 B39, step 2), the notification of the gate: 222.
- The API handler of `workflow_check`, the guard and the wiring: 300. The CLI and MCP commands: 152, 153.
- Layer 1: 100, 101, 102. This task calls it and changes nothing of it.
- Building the environment of a step and resolving a working directory at the start of a step: 200. Reading the schema and checking a result against it: 201.

## 2. Decisions

Each decision names what it follows from. “Concept” is `docs/concept.md`; a number such as “016 B27” is a statement of the specification of that task. Decisions that the concept does not cover are assumptions (section 14).

- **D1. The task is split: layer 2 here, the probes in 223.** A probe runs through the wrapper (section 8, L3), and the wrapper hands its result over in a file. A file that the daemon makes lies in the data root, and only the state store knows the layout (`CLAUDE.md`, “All state access goes through the state store interface”). The layout has no place for a command outside a run (110, design review 1, finding 12; 112 N11), so the probes wait for a state task. 221 and 222 need layers 1 and 2 only (concept, “Preflight check”: “the daemon runs layers 1 and 2”, “pero apply runs the same layers 1 and 2”) and must not wait for it.
- **D2. Layer 2 is a synchronous function over values.** It takes a `Workflow` and the environment of one space as plain references and returns owned values. It is not `async`, needs no runtime, takes no clock and no random value, and touches no state: nothing it does depends on a run or on an accepted version. Reasons: `CLAUDE.md`, “Async runtime” (no interface asks its caller for a `Send` future: there is no future) and “Clock” (a function that needs no time takes none); 134 D3, whose lookup it calls, is synchronous for the same reason. The caller runs every call on a blocking thread; that is a rule for the callers, written in section 13 (“The thread of a call”).
- **D3. Layer 2 writes nothing and opens nothing.** It asks the file system for the kind and the mode of paths, and nothing else: no file is opened, no folder is listed, nothing is created, changed or removed, nothing is run. Reasons: `CLAUDE.md`, “The daemon writes only into the data root”; the gate runs this on every changed file after a pull, so it must be cheap and have no effect (concept, “Gate on reload”); a path that the author of a workflow wrote is never opened, so a named pipe or a device cannot hold the daemon.
- **D4. The caller reads the names of the secrets and passes the result in**, as `Result<&BTreeSet<SecretName>, &SecretsError>`. Reasons: `SecretProvider::names` waits (132), and D2 keeps this function free of waiting; the gate checks many files of one space and reads the names once for all of them (132, section 10: “call `names(space)` once”). The function never sees a secret value: its input holds names only (`CLAUDE.md`, “Secret values never appear in …”; concept, layer 2: “without showing values”).
- **D5. Two entry points.** `check_environment` is layer 2 alone, for the reload, which makes its own check between layer 1 and “the rest of layer 2” (016 B39, steps 2 and 3). `check_file` is layers 1 and 2 for the bytes of one file, as a `CheckReport`, for `pero apply` (016 B29) and for the first two layers of `workflow_check`. Neither can start a probe: the code of this task starts no process (G2), so 221 and 222 cannot run one by mistake (concept: “Probes run only when pero check is called”).
- **D6. The answer is made of the contract types and nothing else.** A fault is a `CheckFinding` with the layer `environment`; a command is a `CheckedCommand`. There is no fault enum of this crate and no code of a finding, because 016 has none and no caller needs one: 221 answers with `refusal()`, 222 lists the findings. The functions return no `Result`: a fault of the environment is the answer, not an error (016 D37).
- **D7. The commands and their keys.** The steps in the order of the file; then `on_success`, `on_failure`, `always`; then the two notification lists as they would run in the space (016 B27; 012 K6). In the mode `extend` a notification list is the commands of the workflow followed by the default commands of the space; in the mode `replace` the commands of the workflow alone. Reason for the order: a finding of layer 1 names a notification command by its position in the file (101 A6), and with the commands of the workflow first that is also its position in the list that runs (101, section 10, the note for 202 and 220). 202 has to keep this order (section 13). Assumption A7.
- **D8. The default notifications of the space are checked with every workflow that extends them** (131, section 10, for 220: “a check of layer 2, for the notifications that a workflow ends up with”; 132, section 10: “checked in the space of the workflow”). A fault of a default command is therefore a finding of every such workflow. The contract has no finding that warns without failing. Assumption A6, for the person.
- **D9. Names.** A variable of `vars` exists when `Space::vars()` holds it, a pool when `Space::pools()` holds it, a secret when the set of `names` holds it; all three already include what the space inherits (131; 132 P3). Concept, layer 2.
- **D10. Secret names that cannot be read.** When the caller passes the error of `names`, and at least one command names a secret, the report has one finding about no single command whose message is the chain of the error, and no finding about a single secret. When no command names a secret, the error is not reported: a step without secrets never depends on a secrets file (132 D20). Reason: 132, section 10 and code review 1; without this rule a missing file of the parent would report every inherited secret as not defined. Assumption A10.
- **D11. Working directories** are resolved by `pero_config::resolve_workdir` with the apps roots of the space and the source root that the caller passes: the root of the file for the reload, the `source_root` of the request for `pero apply` and `pero check` (concept, “Working directory”, “Source root for applied workflows”, “Apps root search order”; 134 L1 to L12; 016 B27). The message of the finding is the chain of the `WorkdirError` (134, section 10, for 220). So an absolute path, a `..` component, a control character and the empty text are refused before the file system is asked (134 L1), and a `./` path without a source root names no folder (016 B27).
- **D12. “The program of a command” is the first word of its command line, and only when that word plainly names a program** (section 6, P2 and P3). A command is a shell text: its first word can be a builtin, an assignment, a keyword, the name of a function, or the start of an expansion, and the check does not parse the shell language. So the rule is one-sided: when the word is made of plain characters only, stands alone, and is not a word that shells do not look up, the shell will try to start exactly that program, and the check looks for it; in every other case the check says nothing. It never reports a program that the shell would not have looked for, with one known limit (D15). Concept, layer 2: “The program of every command, hook and notification is found in the PATH the step will get”. Assumption A1. The rule was compared with `/bin/sh` (bash 3.2), `dash`, `bash` and `zsh` on the design machine (`notes.md`).
- **D13. Found means: a regular file with an execute permission, looked for where the shell looks.** A word without `/` is looked for in the folders of `PATH`; a word with `/` under the working directory of the command, or as it is written when it starts with `/`. Links are followed by the system, as in every lookup of 134 (134 A5, L10), because the shell follows them. The check does not test that the user of the daemon may run the file: the platform module has no such question, and the mode answers the common fault, a script without the execute permission. This is also the check of the concept, “Workflow hooks”: “pero check verifies that the script of every hook exists”: the draft of the concept writes a hook as `run: ./archive_files.sh`. Assumptions A2 and A4.
- **D14. The `PATH` is the setting `path` of the configuration, passed in by the caller.** The function never reads the environment of the daemon process. Concept, “Environments” (“PATH from the configuration”); 130 D11. An entry of `PATH` that is not absolute is relative to the working directory, as for the shell. A command that names the secret `PATH` gets no lookup of a bare word: the name under which a secret is passed is decided by 200 (011, section 9), a secret of that name could replace the `PATH`, and the check never reads a value. Assumption A12.
- **D15. A fixed list of shell words is never looked up** (section 5.3): the reserved words of the shell language and the builtins of bash, dash and the shell of BusyBox. Known limit: a `/bin/sh` that has a builtin outside the list, used as the first word of a command while no folder of `PATH` holds a file of that name, is reported as a program that is not found. The way out is to start the command with `command`. Assumption A3.
- **D16. The program of `probe` is checked like that of `run`** (011, section 9: “layer 2 checks … the programs of `run` and `probe`”). So the gate and `pero apply` reject a file whose probe names a program that is not there, although they never run the probe. Assumption A5.
- **D17. The result check.** `check.file` and `check.schema` must be relative paths: the empty text, an absolute path, a `..` component and a control character are refused, by the rules that 134 has for a working directory (101, section 10: “refuse an empty `check.file` in layer 2”; 101 A14 left the shape of a path to this layer). The schema file is looked for under the resolved working directory of the step (011 A16) and must be a regular file. It is not opened: whether it can be read, is JSON and is a JSON Schema is found by the result check of the first run (201). Concept, layer 2: “Schema files for result checks exist”. `check.file` is not looked for: it exists only after a run. Assumptions A8 and A9.
- **D18. What depends on a working directory that names no folder is not looked at.** Such a command gets the finding of its working directory, and no finding about its programs or its schema file: they would be looked for under that folder. Assumption A11.
- **D19. Bounds.** At most `MAX_FINDINGS` (100) findings and one more that reports the cut, placed as 101 O4 places it (016 B26). Every message has at most 303 characters, no control character and no format character that reorders text, so no text of a workflow, of a path or of the system reaches a log or a terminal raw (101, design review 1, finding 9; 101 M4, M5). In a message, what has no bound of its own stands last, so the cut removes the end of a path and never the reason (F4). `refusal()` of 016 then stays under `MAX_MESSAGE_CHARS`. The list of commands is never cut (K2).
- **D20. No access check in this crate, and no log; what a caller learns through layer 2.** The functions are called behind the guard of 140, which admitted the caller for the command and its space (140, section 14). The three commands that return findings of this layer, `workflow_check`, `workflow_apply` and `daemon_reload`, have the level member (016), so a reader gets no finding and chooses no path. A member chooses paths: the `source_root` of a request is any absolute path, kept as it is written (016 Q13), and the first word of a command can be an absolute path. Through the findings and the folders of the report such a caller learns, for every path that the user of the daemon can look at, whether something is there, whether it is a folder, a regular file or something else, whether a file has an execute permission, and, through a working directory, whether the user of the daemon may enter a folder (134 L9: “cannot enter the folder” against “not found”), with links followed. The cause that the system words in M9 and M18 tells one thing more: of which kind a part of the path above the candidate is, or that the user of the daemon may not search it. The caller learns nothing of a content, a size, an owner or the names in a folder: nothing is opened and nothing is listed (G2), so a name must be guessed. Two more things reach a caller. M3 is the chain of 132, which names the space and the secrets file that failed; for a secret that a space inherits that is the name of the parent and the path of its secrets file, shown to a member of the child, while `daemon_status` shows a parent only to a caller with a level in it (016 B37). And at a reload the paths are chosen by whoever writes to the repository, not by the caller: “a reader gets no finding” holds only while 023 and 222, which decide who may read the findings of a rejected file, keep them to members. That is less than the same caller has by other means: a member can make the daemon run a command of their own, through the probe of `workflow_check` and through a workflow that they apply (016, its note for the person in `docs/open-questions.md`). So layer 2 restricts no path beyond what 134 and S1 refuse, and the point is recorded for the person. Assumption A17. The two functions take no `Admitted` of 140, although 140 tells 220, 221 and 222 that they are called with one: they name no user and choose no space, and the caller passes in the environment of the space that it was admitted for. The function that runs probes takes one (section 8, L2). The crate writes no log in this task, so it cannot log a text of a workflow.
- **D21. Not built.** A warning about a short secret value (121, section 10, a proposal): the check never reads a value, and the contract has no warning. A check that the schema file is a JSON Schema: D17.

## 3. What this task adds and what it changes

- `crates/pero-preflight`: the three public types, the two functions and the two constants of section 5, with their unit tests.
- `crates/pero-preflight/Cargo.toml`: three dependencies (section 10).
- Nothing else. No contract, no other crate, no file of the binary and no frozen test changes.

## 4. Layout and ownership

The task owns the crate `pero-preflight`. The functions of this task are plain library functions; nothing calls them from the binary before 221, 222 and 300.

## 5. Interface

### 5.1 Words

- *The workflow* is the `pero_contracts::workflow::Workflow` that a function is given; *the environment* is the `CheckEnvironment`.
- *A command* is a step, or an entry of one of the five lists of commands of 012 (`CommandList`). *The commands* of a workflow are the list of K1, and *the key* of a command is its `StepKey`.
- *The resolved folder* of a command is the `Ok` of W1: an absolute path, a text.
- *A question* is one call that asks the file system for the kind and the mode of what a path names, following links: `std::fs::metadata`.
- *The chain* of an error is its `Display` text, followed by the `Display` text of every `source()` in turn, joined by a colon and a blank.
- `B(text)` is a text as a message holds it: every character for which `char::is_control` is true, the two separators U+2028 and U+2029, and the format characters that reorder text, U+202A to U+202E and U+2066 to U+2069, replaced by U+FFFD; then cut to its first `MESSAGE_CHARS` characters, with `...` after them when it was longer. `B` of a text has at most 303 characters.
- `Q(text)` is the function Q of 100, M3: the debug form that Rust gives a `str`, in double quotes, of the longest start of the text whose form has at most 64 characters between the quotes, with `...` after the closing quote when the text was cut.
- `rest(text)` is the parts of a text between its `/` characters, without the empty parts and without the parts that are `.`, joined by `/` (as 134 L3). The rest of `./a//b/.` is `a/b`; the rest of `.` and of `./` is empty.
- `J(folder, text)` is the folder when the text is empty; otherwise the folder, a `/` unless the folder ends with one, and the text.

### 5.2 Public items

All at the root of the crate `pero_preflight`.

```rust
use std::collections::{BTreeMap, BTreeSet};

use pero_config::{Config, Pool, SecretsError, Space};
use pero_contracts::api::{CheckFinding, CheckReport, CheckedCommand};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName, Workflow};
use pero_contracts::{ContentHash, SpaceName};

/// The most findings of layer 2 in one answer, not counting the one that reports the cut.
pub const MAX_FINDINGS: usize = 100;

/// The most characters of a message of layer 2 before it is cut.
pub const MESSAGE_CHARS: usize = 300;

/// What layer 2 checks a workflow against: the environment of one space, as values.
#[derive(Debug, Clone, Copy)]
pub struct CheckEnvironment<'a> {
    /// The space. Only its name is used, in messages.
    pub space: &'a SpaceName,
    /// The variables that a step of the space receives. Only the names are used.
    pub vars: &'a BTreeMap<VarName, String>,
    /// The pools that a step of the space may name. Only the names are used.
    pub pools: &'a BTreeMap<PoolName, Pool>,
    /// The names of the secrets that a step of the space may name, or why they could not
    /// be read: the answer of `SecretProvider::names` for the space.
    pub secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
    /// The apps roots of the space in their search order.
    pub apps_roots: &'a [String],
    /// The `PATH` that a step gets: the setting `path`.
    pub path: &'a str,
    /// The default commands of the space for the notification that a workflow failed.
    pub notify_failed: &'a [Hook],
    /// The default commands of the space for the notification that a workflow recovered.
    pub notify_recovered: &'a [Hook],
    /// The root of the source that the workflow belongs to, absent when it has none.
    pub source_root: Option<&'a str>,
}

impl<'a> CheckEnvironment<'a> {
    /// The environment of `space` as the configuration gives it.
    pub fn of(
        config: &'a Config,
        space: &'a Space,
        secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
        source_root: Option<&'a str>,
    ) -> CheckEnvironment<'a>;
}

/// What layer 2 found for one workflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentCheck {
    /// What is wrong, in the order of F2. Every finding has the layer `environment`.
    pub findings: Vec<CheckFinding>,
    /// Every command of the workflow with the folder it resolved to, in the order of K1.
    pub commands: Vec<CheckedCommand>,
}

impl EnvironmentCheck {
    /// True when `findings` is empty.
    pub fn passed(&self) -> bool;
}

/// Layer 2 for one workflow that passed layer 1.
pub fn check_environment(
    workflow: &Workflow,
    environment: &CheckEnvironment<'_>,
) -> EnvironmentCheck;

/// What layers 1 and 2 found for the bytes of one workflow file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    /// `ContentHash::of` of the bytes.
    pub hash: ContentHash,
    /// The workflow, exactly when the bytes passed layer 1.
    pub workflow: Option<Workflow>,
    /// The layers that were run, the findings of the last of them, and the commands.
    pub report: CheckReport,
}

/// Layers 1 and 2 for the bytes of one workflow file.
pub fn check_file(bytes: &[u8], environment: &CheckEnvironment<'_>) -> FileReport;
```

`CheckEnvironment` is `Send + Sync` for every lifetime; `EnvironmentCheck` and `FileReport` are `Send + Sync + 'static`. So a closure that owns a `Config`, a `Space`, the answer of `SecretProvider::names` and the bytes of the files can build the environment and call the functions on another thread, and return their answers: that is how the callers use them (section 13, “The thread of a call”). The crate has no error type: no function of this task fails.

### 5.3 The shell words

The 78 words that the check never looks up (P3). They are the reserved words of the shell language and the builtins of bash, dash and the shell of BusyBox, as far as they are made of plain characters (P2); `:`, `[`, `[[`, `{`, `}` and `!` are not, and need no entry.

```text
.         alias     bg        bind      break     builtin   caller    case
cd        chdir     command   compgen   complete  compopt   continue  coproc
declare   dirs      disown    do        done      echo      elif      else
enable    esac      eval      exec      exit      export    false     fc
fg        fi        for       function  getopts   hash      help      history
if        in        jobs      kill      let       local     logout    mapfile
popd      printf    pushd     pwd       read      readarray readonly  return
select    set       shift     shopt     sleep     source    suspend   test
then      time      times     trap      true      type      typeset   ulimit
umask     unalias   unset     until     wait      while
```

The list is not a public item. A word is compared with it byte for byte: `Echo` and `EXEC` are not shell words.

## 6. Behaviour

### The environment

- V1. `CheckEnvironment::of(config, space, secrets, source_root)` returns the value whose `space` is `space.name()`, `vars` is `space.vars()`, `pools` is `space.pools()`, `apps_roots` is `space.apps_roots()`, `path` is `config.path()`, `notify_failed` is `space.notify_failed()`, `notify_recovered` is `space.notify_recovered()`, and whose `secrets` and `source_root` are the two arguments. It reads nothing else and asks nothing of the file system.
- V2. The functions use the fields of the environment as they are given, whoever built the value. Nothing of it is checked for its own sake: a root that is not absolute, an empty `path` and an empty list of roots are values like any other, and what they give is said by W1 and P5.
- V3. Of `vars` and `pools` only the keys are used. No value of a variable and no member of a `Pool` changes an answer.

### The commands

- K1. The commands of the workflow, in their order:
  1. every entry of `steps`, in the order of the list, with the key `StepKey::Step(id)`;
  2. every entry of `on_success`, then of `on_failure`, then of `always`, with the key `StepKey::Entry { list, index }`, where `index` is the position in the list from 0;
  3. the entries of the list `notify_failed`: those of `notify.failed` of the workflow, and after them, when `workflow.notify_mode()` is `NotifyMode::Extend`, those of `environment.notify_failed`. The key is `StepKey::Entry { list: CommandList::NotifyFailed, index }`, where `index` is the position in this joined list from 0;
  4. the entries of the list `notify_recovered`, built in the same way from `notify.recovered` and `environment.notify_recovered`.

  A workflow without a `notify` block has the mode `extend` and no commands of its own. In the mode `replace` the default commands of the space are no commands of the workflow: they are not looked at and give no finding.
- K2. `commands` of the answer has exactly one `CheckedCommand` for every command, in the order of K1, with the key as `step`. This holds for every answer, also when the findings were cut (F3). In a cut answer a command can therefore stand without a `workdir` while its finding of W1 is among those that were cut; the finding with M19 says that the list is not whole. 016 B27 words the rule without this case (“a finding with the same `step` then says why”); its wording goes to the contracts owner with 025 (section 12), and until then this statement is what the function answers.
- K3. What is looked at for a command: `workdir`, `run` and `secrets` of every command, and `pool`, `probe` and `check` of a step. A default command of the space is looked at exactly like a command of the workflow, with the same environment and the same source root (134 A21).

### Names

- N1. For every entry of `workflow.vars`, in the order of the list, that is not a key of `environment.vars`: one finding about no single command, with the message M1.
- N2. When `environment.secrets` is `Ok(names)`: for every command, and for every entry of its `secrets` in the order of the list, that `names` does not hold: one finding with the key of the command and the message M2.
- N3. When `environment.secrets` is `Err(error)`:
  1. when at least one command (K1) has an entry in `secrets`: one finding about no single command, whose message is M3, the chain of the error. No command gets a finding about a secret;
  2. when no command has an entry in `secrets`: the error gives no finding.
- N4. For every step whose `pool` is present and not a key of `environment.pools`: one finding with the key of the step and the message M4.

### Working directories

- W1. For every command, `pero_config::resolve_workdir(workdir, environment.apps_roots, environment.source_root)` is called once, with the `workdir` of the command as it is, absent when the command names none. `Ok(path)` gives the command the `workdir` `Some(path)` in `commands`, and no finding. `Err(error)` gives it the `workdir` `None` and one finding with the key of the command and the message M5, the chain of the error.
- W2. So, by 134: the folder is looked for under the source root when the working directory is `.` or starts with `./`, and otherwise in the apps roots in their order; a `./` path without a source root, an absolute path, a `..` component, a control character and the empty text resolve to no folder; links are followed; an absent working directory is the first apps root that exists.
- W3. The check asks nothing else about a working directory.

### Programs

- P1. For every command whose working directory resolved to a folder, two texts are looked at, in this order: its `run`, and for a step its `probe` when it has one. A command whose working directory resolved to no folder gets no finding of P4 to P6.
- P2. *The first word* of a text. The characters space (U+0020), tab (U+0009) and line feed (U+000A) at the start of the text are passed over. The word is the longest run of *plain characters* that follows: `A` to `Z`, `a` to `z`, `0` to `9`, `_`, `-`, `.`, `/` and `+`.
- P3. A text *names a program*, and its first word is then *the program word*, when all of these hold:
  1. the word is not empty;
  2. the character after the word is the end of the text, a space, a tab or a line feed;
  3. the first character after the word that is neither a space nor a tab is not `(`;
  4. the word does not start with `-` or `+`;
  5. no part of the word between its `/` characters is `..`;
  6. the word is not one of the shell words of section 5.3.

  A text that does not name a program is not looked at any further and gives no finding. Among others: `A=1 tool`, `"tool" x`, `$TOOL x`, `tool;echo`, `tool|cat`, `tool>out`, `tool () { :; }`, `# note` followed by a command on the next line, `(tool)`, `{ tool; }`, `! tool`, `~/bin/tool`, `tool*`, `../bin/tool`, `..`, `-x`, `exec tool`, `cd app && ./run.sh`, `if tool; then …`, `time tool`, and a word that is followed by a carriage return.
- P4. A program word with a `/`. Its *candidate* is the word itself when it starts with `/`, and otherwise `J(folder, rest(word))` with the resolved folder of the command. One question is asked about the candidate:
  1. the question fails with the error kind `std::io::ErrorKind::NotFound`, which is “nothing is there” and is also what the system answers for a link that leads nowhere: a finding with M6;
  2. the question fails with any other kind, as it does for a path below a regular file and for a folder that may not be searched: a finding with M9;
  3. the candidate names something that is not a regular file: a finding with M7;
  4. it names a regular file whose mode has none of the three execute permissions (`mode & 0o111 == 0`): a finding with M8;
  5. otherwise no finding.
- P5. A program word without a `/`. When the `secrets` of the command hold the name `PATH`, nothing is asked and there is no finding. Otherwise the *entries* of `environment.path` are its texts between the `:` characters, in their order; an empty `path` has one entry, the empty text. The *place* of an entry is the entry itself when it starts with `/`, and otherwise `J(folder, entry)` with the resolved folder of the command, so the empty entry is the folder itself. The *candidate* of an entry is `J(place, word)`. The entries are asked in their order, one question each:
  1. the candidate names a regular file whose mode has an execute permission: the program is found; no further entry is asked and there is no finding;
  2. anything else, a failed question included: the next entry is asked.
- P6. When P5 found the program in no entry:
  1. when a candidate named a regular file without an execute permission: a finding with M8 and the first such candidate in the order of the entries;
  2. otherwise one more question is asked, about `J(folder, word)`. When it names a regular file whose mode has an execute permission: a finding with M11, the advice to write `./` in front of the word. Otherwise, a file without an execute permission included: a finding with M10.
- P7. Every finding of P4 to P6 has the key of the command. `{field}` of its message is `run` or `probe`, the text that was looked at. A step can have one for each.
- P8. Nothing but the first word of a text is looked at. The check never starts the program and never opens it.

### The result check

- S1. For a step with a `check`, the text of `check.file` is judged first and that of `check.schema` second. For each, the first of these rules that applies gives one finding with the key of the step:
  1. the text is empty: M12;
  2. it holds a character for which `char::is_control` is true: M13;
  3. it starts with `/`: M14;
  4. one of its parts between the `/` characters is `..`: M15.

  `{field}` is `check.file` or `check.schema`, and `{base}` is `the output folder of the step` for `check.file` and `the working directory of the step` for `check.schema`.
- S2. Nothing else is asked about `check.file`, and nothing of the file system: the file exists only after a run.
- S3. When the text of `check.schema` passed S1 and the working directory of the step resolved to a folder, one question is asked about the candidate `J(folder, rest(schema))`:
  1. the question fails with the error kind `std::io::ErrorKind::NotFound`: a finding with M16;
  2. the question fails with any other kind: a finding with M18;
  3. the candidate names something that is not a regular file: a finding with M17;
  4. otherwise no finding. The file is not opened, and its mode is not looked at.
- S4. When the working directory of the step resolved to no folder, S3 asks nothing and gives no finding. S1 still applies.

### Findings

- F1. Every finding has the layer `CheckLayer::Environment`.
- F2. The order. First the findings about no single command: the finding of N3 when there is one, then those of N1. Then the findings of the commands, in the order of K1, and for one command in this order: N2, N4, W1, P4 to P6 for `run`, P4 to P6 for `probe`, S1 for `check.file`, then S1 or S3 for `check.schema`.
- F3. The cut. Let the general findings be those about no single command and the command findings the others, each in the order of F2. When they are at most `MAX_FINDINGS` together, `findings` is the general findings followed by the command findings. Otherwise let k be the smaller of `MAX_FINDINGS` and the number of general findings: `findings` is the first k general findings, then one finding about no single command with the message M19, then the first `MAX_FINDINGS` − k command findings. So an answer has at most 101 findings.
- F4. The message of every finding is `B` of the text that the table gives, so it has at most 303 characters and none of the characters that `B` replaces. In every row, a value that has no bound of its own, `{candidate}`, stands at the end, behind the reason and the cause, so the cut of `B` removes the end of a path first.

  | # | From | Text |
  | --- | --- | --- |
  | M1 | N1 | `the space {space} has no variable {name}` |
  | M2 | N2 | `the secret {name} is not defined in the space {space}` |
  | M3 | N3 | the chain of the `SecretsError` |
  | M4 | N4 | `the space {space} has no pool {name}` |
  | M5 | W1 | the chain of the `WorkdirError` |
  | M6 | P4 | `{field} starts with the program ` + Q(word) + `, and nothing is at {candidate}` |
  | M7 | P4 | `{field} starts with the program ` + Q(word) + `, which is not a regular file: {candidate}` |
  | M8 | P4, P6 | `{field} starts with the program ` + Q(word) + `, which has no execute permission: {candidate}` |
  | M9 | P4 | `{field} starts with the program ` + Q(word) + `, which the daemon cannot look at: {cause}: {candidate}` |
  | M10 | P6 | `{field} starts with the program ` + Q(word) + `, which is in no folder of the PATH that the configuration gives to steps` |
  | M11 | P6 | the text of M10, followed by `; to run the file of that name in the working directory, write ./ in front of it` |
  | M12 | S1 | `{field} is empty: it names a file, relative to {base}` |
  | M13 | S1 | `{field} ` + Q(text) + ` holds a control character` |
  | M14 | S1 | `{field} ` + Q(text) + ` is an absolute path: it is relative to {base}` |
  | M15 | S1 | `{field} ` + Q(text) + ` holds the path component ".."` |
  | M16 | S3 | `check.schema ` + Q(schema) + ` names no file: nothing is at {candidate}` |
  | M17 | S3 | `check.schema ` + Q(schema) + ` names something that is not a regular file: {candidate}` |
  | M18 | S3 | `check.schema ` + Q(schema) + ` names a path that the daemon cannot look at: {cause}: {candidate}` |
  | M19 | F3 | `more than 100 faults were found in the environment, and only the first 100 are listed` |

  `{space}` and `{name}` are the `Display` texts of the names; `word` is the program word, which `Q` puts into double quotes and cuts after 64 characters; `{candidate}` is written as it is; `{cause}` is the `Display` text of the `std::io::Error` of the question, which the system words.
- F5. The fixed text of every row starts with a lower-case letter and has no full stop at its end, and so does every chain of M3 and M5 as 132 and 134 word them. A message that ends with a value ends as the value ends: the rows M6 to M9 and M16 to M18 end with `{candidate}`, and the chains of M3 and M5 can end with a path or with a cause of the system. So a message ends with a full stop only when `B` cut it, and it then ends with `...`, or when the path or the cause at its end ends with one, as in `nothing is at <t>/own/run.`. What a message holds of the workflow: the names of variables, secrets and pools; through `Q`, at most 64 characters of a program word and of a path of the result check; in `{candidate}`, the whole program word or schema path behind the resolved folder, bounded by `B` alone; and in M5 what 134 puts into the chain of a `WorkdirError`.
- F6. No message holds the value of a secret or of a variable: the functions are given no value of a secret, and they do not use the value of a variable (V3).
- F7. The same workflow, checked twice against equal environments while nothing on the disk changes, gives equal answers (016 B26).

### The report of a file

- R1. `check_file(bytes, environment)` calls `pero_workflow::check_bytes(bytes)` once. `hash` of the answer is its `hash`, which is `ContentHash::of(bytes)`, whatever the layers find.
- R2. When layer 1 found a fault: `workflow` is `None`, and `report` has the `layers` `[File]`, the `findings` that `FileCheck::findings()` gives, unchanged and in their order, and no `commands`. Nothing is asked of the file system and nothing of the environment is used.
- R3. When layer 1 found nothing: `workflow` is `Some` of the workflow of the file, and with `check = check_environment(&workflow, environment)` the `report` has the `layers` `[File, Environment]`, the `findings` of `check` and the `commands` of `check`.
- R4. `layers` never holds `CheckLayer::Probe`. So `report.passed()` of an answer of this function means that layers 1 and 2 found nothing, and it is not the answer of `workflow_check`, which 016 B25 gives three layers when nothing was found.
- R5. `report.refusal()` of every answer has at most `pero_contracts::api::MAX_MESSAGE_CHARS` characters in its message.

### General rules

- G1. No input makes a function of this task panic: no `Workflow` value, also one that would not pass layer 1 (no steps, 1,500 steps, steps that share an id, a NUL in a text, an empty `run`), no value of the environment, no bytes, and no name, kind or mode of anything on the disk.
- G2. The functions create, change, remove, open, list and lock nothing, start no process and no thread, and open no connection. They ask the file system only the questions of W1 (through `resolve_workdir`), P4 to P6 and S3. In particular a candidate that is a named pipe is answered as “not a regular file” without being opened.
- G3. The functions read nothing of the process: not its environment, its current directory, its user or a clock. They are not `async`, keep nothing in a `static` and return nothing that borrows from their arguments. After a call the crate holds no memory of it.
- G4. The crate writes no log and prints nothing.
- G5. The documentation at the head of the crate says what a report without findings means and what it does not (section 7), in these words or in others.

### Workspace

- X1. `crates/pero-preflight/Cargo.toml` names `pero-config`, `pero-contracts` and `pero-workflow` under `[dependencies]`, and `tempfile` under `[dev-dependencies]`, each with `workspace = true`, and nothing else. So `cargo tree -p pero-preflight -e normal --depth 1` lists the crate and exactly these three: `pero-config`, `pero-contracts` and `pero-workflow`. The statement speaks of what the crate names itself; what its dependencies bring with them is theirs, and that the code of this crate uses no runtime is held by G2 and G3.
- X2. `scripts/check.sh` passes.

## 7. What a report without findings does not say

A report of layers 1 and 2 without findings says: at the moment of the check the file is a valid workflow, the space has every variable, secret and pool that it names, every working directory names a folder that the daemon’s user may enter, the first word of every command, where it plainly names a program, names a regular file with an execute permission, and every schema path names a regular file. It does not say that the workflow will run. Deliberately not checked:

- **The rest of a command.** Only the first word is looked at (P8). Programs after a pipe, in a later line, behind `exec`, `env`, `cd … &&` or a variable, programs that a script starts, and a script that is the argument of an interpreter (`sh notify.sh`, `uv run fetch.py`) are not looked for.
- **Permissions.** A program is found when one execute permission is set for anybody; a working directory when it can be entered (134 L9); a schema file when it is a regular file. Whether the daemon’s user may run or read them is not tested.
- **The content of anything.** No file is opened. A schema file that is not a JSON Schema, and a program that is not a program, pass.
- **`check.file`.** It does not exist before a run.
- **Values.** That a secret has a useful value, that it is not empty or short, and what a variable holds. Only names are compared.
- **Capacity.** The limit of a pool, the global limit, the size of the environment of a step, a name that collides with a variable that the engine sets (200).
- **The schedule.** It is layer 1, judged against the zone database of the daemon’s machine at the moment of the check (102 R10).
- **Other files.** Whether another file of the space names the same workflow is the check of the reload (016 B39, step 2).
- **The application.** Whether the program can reach its database or its API is the probe, layer 3 (section 8), and a probe proves only what its author made it test.
- **The future.** The check is a picture of one moment. An application that is deployed or removed later changes the answer; the engine looks every working directory up again at every start of a step (134, section 10).

One thing is reported although the command might run: D15.

## 8. Layer 3, the probe: decisions for 223

This task builds none of this. These decisions settle what the design of 223 starts from; where one of them is an assumption it is in section 14, and 223 writes the exact interface and the test cases.

- **L1. A function of its own, called by `workflow_check` alone.** The probes are run by a separate `async` function of this crate, after `check_file` found nothing. `pero apply` and the reload call only the functions of this task, which cannot start a process. So “layers 1 and 2 only” is a property of what is called, not of a flag. Concept, “Gate on reload”; 016 B25.
- **L2. Who may ask: a member of the space.** `workflow_check` has the level member in the contract (016), so the guard refuses a reader before anything runs: a reader cannot make the daemon run a command. The function takes the `Admitted` of 140, refuses a caller below member in the space of the request with a typed error, as a second check next to the command it guards, and writes one line to the daemon log at the level `info` for every check that starts a probe: who, which space, which workflow, how many probes (016, section 11, the advice for 220). It logs no command text. What a member gains through a probe is the note for the person of 016 in `docs/open-questions.md`; section 14 adds a recommendation.
- **L3. Through the wrapper.** A probe is started with `pero_wrapper::Launcher::start`, like a step. Reasons: one crate sends signals and knows how a process group is stopped (120, 122); the wrapper enforces the time limit by itself, so a probe ends also when the daemon dies while it runs, and it runs with secrets; the wrapper masks the output (121); `CLAUDE.md`: “Every step runs through the wrapper, in its own process group”. Running `sh` from the daemon and reading its output into memory was considered and rejected: it would repeat the stop sequence in a second crate, leave a probe without a limit when the daemon dies, and make the daemon use the mask and the log encoder that 121 keeps for the wrapper process (121 D17, Y9).
- **L4. The environment is the one a step gets**, built by the function that 200 builds for a step, passed in by the caller of the probe function, because this crate does not depend on the engine (concept, build plan). A probe has no run: it gets `PATH`, the variables of the space and the secrets of its step, and iteration 1 of this design gave it none of the variables of a run. Concept, layer 3: “It runs in the step’s environment, with its secrets”. Design review 1 of this task (finding 11) adds, and 223 starts from it: a program that reads `PERO_PARAM_…` or its output folder when it starts would fail such a probe for no reason of the application. So 223 does not start from “none”: it gives a probe the parameters with their defaults, decides every variable of a run by its name, together with 200, and marks the result for the person, because the words of the concept are wider than “no variable of a run”.
- **L5. The secrets** of a probe are fetched with `SecretProvider::fetch(space, &step.secrets)` right before its start, go into its environment and into `StepStart::mask`, and are kept nowhere else (132, section 10).
- **L6. The time limit** is a constant of the crate, 30 seconds for one probe (`StepStart::timeout`), with a wait of 5 seconds after the termination signal (`StepStart::grace`) in the place of the minute of a step. The timeout of the step does not apply: it is sized for the work, and a probe is “a short check” (concept: “a short timeout”). The probes of one check run one after the other, in the order of the steps, and every probe runs, also after one failed. All probes of one check together get 5 minutes, which ten probes that hang reach; a probe that would start later is not started and gets a finding that says so and names the bound. A command of the API is not ended by its client (150 D6, N3), so without this bound a file with many probes that hang would hold a check for hours. The three values are assumptions for the person.
- **L7. How a probe is stopped.** By the wrapper: at the time limit it sends the termination signal to the process group of the probe, waits the 5 seconds, then kills the whole group (120; 122). When the future of the probe function is dropped, which is what the end of a stop does to a running `workflow_check` (150 Z4, and its note for 220), a guard calls `Stopper::request_stop()`, and the wrapper runs the same sequence. Nothing in this crate sends a signal itself.
- **L8. Where the output goes** (the question of 110, design review 1, finding 12). Into a log file that the wrapper writes, in a place of the data root that the state store gives for one probe (117), next to the result file of the wrapper. “Returned in the answer and written nowhere” is not possible through the wrapper, which hands its result over in a file. The wrapper is the one writer of both files; the daemon reads them once through the state store when the wrapper has ended, and the state store removes them. What a crash leaves behind is swept by 117. The log is bounded by the cap of 123 and by the time limit. The place is the one that 117 gives to every command without a run; the default failed notification of the gate (222) is the other one (section 12).
- **L9. What comes back.** The report has no member for the output of a probe (016 A33), so it travels in the message of the finding, which says how the probe ended (016 B28) and quotes the last line of its output that is not blank, through `Q` with a larger bound: for example `the probe ended with the exit code 3; its last line was "connection refused: db.internal:5432"`. The quoted line has a bound of its own and passes `B` like every text of a message. The line was masked by the wrapper before it reached the file, so no secret value is in it as far as the wrapper masks (016, section 11: “masked as in a step log”; 121 D10 masks every value that is not empty); a value that the program transforms before it prints it is the known limit of the concept. A probe that ended with the exit code 0 gives no finding and nothing of its output is returned. The other endings: stopped at the time limit, ended by a signal, not started. A member of 016 for more of the output would be a contracts task; it is not needed for this.
- **L10. The report.** The probe layer runs only when layers 1 and 2 found nothing; its findings have the layer `probe` and the key of the step; a report of `workflow_check` without findings has all three layers, also for a workflow without a probe (016 B25).
- **L11. Dependencies of 223:** `pero-wrapper`, `pero-state`, `pero-access`, `tokio` and `log` come into the crate with it, not with this task.
- **L12. Tests of 223** start real processes: the rules of 120, section 6, and of 121, section 7, bind them.

## 9. Example

The workflow, checked with `check_file` against the space `archive`, whose environment holds the secret `SLACK_WEBHOOK`, no variable and no pool, the apps roots `/srv/pero/apps-archive` and `/srv/pero/apps`, the `PATH` `/opt/tools/bin`, no default notification and the source root `/home/bob/portal`. On the disk: `/opt/tools/bin/uv` with the mode 755; the folders `/srv/pero/apps-archive`, `/srv/pero/apps/tasks/portal`, `/srv/pero/apps/hooks` and `/home/bob/portal`; `/srv/pero/apps/quarantine_files.sh` with the mode 755; `/srv/pero/apps/hooks/notify_slack.sh` with the mode 644.

```yaml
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
```

`layers` is `["file", "environment"]`. The `Display` texts of the findings:

```text
the space archive has no variable PORTAL_API_URL
fetch: the secret PORTAL_TOKEN is not defined in the space archive
fetch: check.schema "schemas/fetch.schema.json" names no file: nothing is at /srv/pero/apps/tasks/portal/schemas/fetch.schema.json
load: the working directory "./loader" is not found: nothing is at /home/bob/portal/loader
on_failure.0: run starts with the program "./quarantine_files.sh", and nothing is at /srv/pero/apps-archive/quarantine_files.sh
notify_failed.0: run starts with the program "./notify_slack.sh", which has no execute permission: /srv/pero/apps/hooks/notify_slack.sh
```

The commands: `fetch` with `/srv/pero/apps/tasks/portal`, `load` with no folder, `on_failure.0` with `/srv/pero/apps-archive`, `notify_failed.0` with `/srv/pero/apps/hooks`.

Three things to see. `fetch.py` is not looked for: it is an argument of `uv`. `load` gets no finding about `./load.sh`, because its working directory names no folder (D18). And the hook without a `workdir` runs in the first apps root that exists, the one of the space (134 A15), so its script is looked for there and not in the main apps root, where it lies: the check reports what the run would meet. `report.refusal()` is `the workflow file fails the preflight check, finding 1 of 6: the space archive has no variable PORTAL_API_URL`.

The prototype of design 2 produced these findings with the same files under a temporary folder (`notes.md`).

## 10. Dependencies

All three are crates of the workspace and already in `[workspace.dependencies]`; none is new to the binary.

| Dependency | Why |
| --- | --- |
| `pero-contracts` | The workflow types, the names, `StepKey`, and the answer types `CheckFinding`, `CheckedCommand`, `CheckReport` |
| `pero-workflow` | `check_bytes`, layer 1 (101, section 10) |
| `pero-config` | `resolve_workdir` (134), and the types `Config`, `Space`, `Pool` and `SecretsError` of the interface |
| `tempfile`, for tests only | Unit tests ask the file system and work in temporary folders (`CLAUDE.md`, “Tests”) |

No `thiserror`: the crate has no error type yet (D6). No `tokio`, no `log`: D2, D20. The build plan lists access, the wrapper and the state store for this part; they come with 223, 221 and 222, in the task that first uses each (`CLAUDE.md`, “Dependencies”).

## 11. Files this task may touch

- `crates/pero-preflight/Cargo.toml` and `crates/pero-preflight/src/**`
- `Cargo.lock`: the three edges of `pero-preflight`
- `tasks/220-preflight-layers/**`
- `docs/open-questions.md`, the section `## 220-preflight-layers` only
- By the acceptance test author: `tests/acceptance/tests/preflight_layers/**`, all new, one test target with a `main.rs` that lists its modules; one line in `tests/acceptance/Cargo.toml` under `[dev-dependencies]`, `pero-preflight = { workspace = true }`; and the one edge that it adds to `Cargo.lock`.

Nothing else: no contract, no other crate, no file of `crates/pero`, no frozen test.

## 12. Split and what is needed elsewhere

### Split

This task is one pull request: about 500 lines of product code in one crate (the prototype of the design is about 530 lines), its unit tests, and an acceptance target of pure function calls on temporary folders.

| Id suggestion | Scope | Depends on |
| --- | --- | --- |
| `117-state-probe-files` | State store: a place in the data root for a command that belongs to no run: the probe of a check (223) and the default failed notification of the gate (222). The paths of its result file and its log file, reading the result and the end of the log, removing both, and sweeping what a crash left. New methods follow the crate rule on links of 113 from the start. Answers 110, design review 1, finding 12, and 112 N11 | 110, 112, 113 |
| `223-preflight-probes` | Layer 3 of `pero check`: runs the probes of a workflow that passed layers 1 and 2, through the wrapper, with the environment and the secrets of the step, a time limit and masked output; the report with three layers; a log line for every check that starts a probe. Starts from section 8 and from finding 11 of design review 1 | 220, 117, 121, 122, 123, 132, 140, 200 |

This is the split as the board has it after design review 1. 117 does not wait for 116: 116 brings the old methods of the state store to the rule on links, and new methods can follow that rule from their first version. 223 needs 200 for the function that builds the environment of a step (L4). 222 depends on 117 too: the notification of the gate is a command without a run. 300 depends on 223: until it is merged, nothing can answer `workflow_check` as 016 B25 asks. 221 needs neither.

### Needed in a contract

Nothing blocks this task. Two things would be changes of a contract and are written up here for the main session and the contracts owner:

- **The order of an extended notification list.** 012 says that the key of a notification command is its position “in the list that ran: the default of the space extended or replaced by the workflow”, and no contract says which part comes first. This task takes the commands of the workflow first (D7), as 101 advises. One sentence in the comment of `StepKey::Entry` and in 012 K6 fixes it for 202 as well. This is `025-contracts-notify-order` on the board, a wording task of the contracts owner after 012 and 016, merged before the design of 202.
- **A cut answer and 016 B27.** B27 says of a command without a `workdir` that “a finding with the same `step` then says why”. With more than 100 findings that finding can be among those that were cut (K2). The bound is right and the contract names none, so B27 needs one clause: unless the findings were cut. It goes to the contracts owner with 025. Until then layer 2 answers as K2 and F3 say: every command, at most 101 findings, and the finding with M19 whenever something was cut.
- **Warnings.** A finding is always a failure. A fault of a default notification of the space (D8) and a short secret value (D21) would be better as a warning; so would be a program that is not found, if the person finds D12 too strict for the gate. That needs a member of `CheckFinding` and rules for apply and reload. Not asked for now.

### Found on the way

A command whose text starts with `-` or `+` never runs: the wrapper starts `/bin/sh` with the two arguments `-c` and the command (120 C1), and every shell on the design machine reads such a text as an option of the shell and ends with a usage error (`notes.md`). Layer 2 says nothing about such a command (P3). The follow-up for the wrapper is on the backlog of the board, level P3, after 123; design review 1 measured that `sh -c -- <text>` runs such a text in bash 3.2 and in dash on macOS, which is still to be checked with dash on Linux and with BusyBox.

## 13. Notes for other tasks

### The thread of a call

A rule for every task that calls `check_environment` or `check_file`: 221, 222, 223 and 300. It is a rule and not advice: a caller that wants to call in place writes into its specification why no question of that call can hang.

- T1. **Every call runs on a thread of the blocking pool**, through `tokio::task::spawn_blocking`, with the stack that the pool gives by default, and never on the thread of the runtime. The functions block for as long as the file system takes, and three things make that long. The questions grow with the commands times the entries of `PATH`: 1,000 steps against 30 folders ask more than 60,000 questions, which takes about 90 milliseconds on a local disk (section 15). A request chooses paths: the `source_root` and an absolute program word (D20). And an apps root, a source or an entry of `PATH` can lie on a network volume or behind an automount, where a question takes seconds or does not return. On the thread of the runtime that stops the schedule, the notice of finished children and the API for as long as it lasts (`CLAUDE.md`, “Async runtime”: work that blocks for long goes to `spawn_blocking`). The stack: layer 1, which `check_file` runs, needs up to 160 KiB in a release build and over 1 MiB in a debug build (101, design review 1, finding 11). The pool of Tokio gives 2 MiB by default, and 300 does not lower it.
- T2. **The closure owns what the environment borrows from.** `spawn_blocking` takes a closure that is `Send + 'static`, and a `CheckEnvironment` borrows. So the caller moves owned values into the closure and builds the environment inside it: a clone of the `Config` and of the `Space`, which are both `Clone` and hold small maps and lists, or an `Arc` of each if 300 keeps them so; the answer of `SecretProvider::names` by value, which the caller awaited before, on the thread of the runtime, because `names` waits; the source root as a `String`; and the bytes. Inside the closure: `CheckEnvironment::of(&config, &space, names.as_ref(), source_root.as_deref())`, then the call. The closure returns the answer, which is owned and `Send`. For the files of one space at a reload it is one closure for all of them and not one for each file: it builds the environment once, and `CheckEnvironment { source_root: Some(root), ..base }` is the environment of each file. Case 117 holds that such a closure compiles against the real types and gives the answers of a call in place.
- T3. **A call may not return.** A question to a volume that hangs blocks in the system, and nothing can interrupt it: a blocking thread cannot be cancelled, and dropping its `JoinHandle`, or the command that awaits it, leaves the thread where it is. What follows:
  1. *For the command that waits.* The caller keeps awaiting; it does not try to end the call and does not answer in its place. The command has no answer for as long as the call lasts: the server sets no limit on a command (150 A5), and a client that goes away does not end it (150 N3). The daemon goes on, because the thread of the runtime is free. Such a command holds one connection of the server and one thread of the pool until the system answers, as a lookup of 140 does (140, section 12). A limit on the wait by the clock, after which the command answers with an error while the thread stays, is for the task of the caller to decide; this design asks for none.
  2. *The check comes before every write.* The caller awaits the answer before it changes anything, which is the order of 016 B29 and B39, and it holds nothing across the wait that other work needs. A check that never returns then leaves nothing half done.
  3. *One check of a space at a time.* The reload and the periodic check (222) do not start a closure for a space while an earlier one for that space has not returned. Otherwise a volume that hangs takes one more thread of the pool, which has 512, at every period.
  4. *The end of the daemon.* The stop of the server drops the commands that wait (150 Z4); it does not end a blocking thread. A runtime that is dropped in the plain way waits for every blocking thread, so the daemon would not exit. 300 ends the runtime with `shutdown_background()`, as 140 asks for its lookups (140, section 14, the note for 300; 134, design review 1, finding 8). Nothing of a check has to finish: the functions write nothing (D3), so a thread that is left behind leaves nothing behind.
- T4. **What a call holds.** While it runs: the owned values of T2 and its stack. Afterwards: nothing (G3).

### The tasks

- **221 (`pero apply`).**
  1. Read the names once: `provider.names(space).await`. Then call `check_file` on a blocking thread, by the rule above: the closure owns the configuration, the space, the names, the `source_root` of the request and its text, builds `CheckEnvironment::of(&config, &space, names.as_ref(), source_root.as_deref())` and returns `check_file(yaml.as_bytes(), &environment)` (T1, T2).
  2. `report.refusal()` is the answer of 016 B29 when it is `Some`. Otherwise `workflow` is `Some`, its `name` is the workflow of the request, and `hash` is the hash of 016 B31.
  3. Await the answer before anything is written (T3). The check and the write are two moments: the environment can change between them, and the engine meets that at the start of a step (134, section 10).
- **222 (the reload and the periodic check).**
  1. For one space of one reload: read the names once, then run one closure on a blocking thread for all files of the space, by the rule above (T1, T2). Inside it the environment is built once; it is `Copy`, so for every file `CheckEnvironment { source_root: Some(file.source_root()), ..base }` is the environment of that file (016 B39: “with the root of the file as the source root”). The scan and the reads of 134 are blocking work of the same kind (134, section 10, point 9) and fit into the same closure.
  2. Layer 1 is `pero_workflow::check_bytes`; then your check of 016 B39, step 2; then `check_environment(&workflow, &environment)` is “the rest of layer 2”. Its `findings` are the findings of a rejected entry.
  3. Nothing is kept between two calls (G3). The cost of 100 files, and of a long `PATH`, is in section 15.
  4. A file that is rejected for a program or a folder that appears later is accepted by the next reload, not by the periodic check, which sees changes of the workflow files only (134, section 10, point 7).
  5. The default failed notification of the space is checked with every workflow that extends it (D8). When it is broken, every changed file of the space is rejected, and the notification of the gate is that broken command: write the rejection to the daemon log too. That notification is a command without a run: its place in the data root is 117.
  6. 102 R11 is yours: an accepted workflow whose zone later disappears is not a matter of this layer.
  7. At most one closure for a space at a time, for the reload and the periodic check together, and nothing is changed before its answer is there (T3). Who may read the findings of a rejected file is yours and 023’s to decide; D20 counts on members only.
- **223 (the probes).** Section 8, and finding 11 of design review 1. The first two layers of `workflow_check` are one call of `check_file` on a blocking thread, by the rule above; the probes run only when `report.passed()`, and the report then gets the third layer. When the command is dropped at a stop, a probe that runs is ended (L7); a call of `check_file` that runs is not, and need not be (T3).
- **117 (the place of a command without a run).** Section 8, L8, and section 12: the probe of a check and the default failed notification of the gate.
- **200 (the engine).** Resolve every working directory with `resolve_workdir` at every start, as 134 says; this layer shows the folder of the moment of the check. `PATH` of a step is `Config::path()`, and layer 2 assumes that nothing but a secret named `PATH` can replace it (D14): when you decide the name under which a secret is passed, say what a secret `PATH` gives. Set `PATH` also when the setting `path` is the empty text: P5 reads the empty text as the working directory, as the shell reads `PATH=`, while a `PATH` that is not set means the default of the shell. The function that builds the environment of a step is needed by 223 for a probe, without a run (L4): keep the part that does not depend on a run callable by itself.
- **201 (the result check).** Refuse in `check.file` and `check.schema` what S1 refuses, and look the schema up as S3 does, `J(folder, rest(schema))` under the resolved folder of the step, so that the check and the run agree. Layer 2 reports and grants nothing: whatever it answered, the result check opens the schema itself at the run, through `pero_platform::open_regular` of 135 and with a bound on the size, because the path can name something else by then: a file that was replaced, a link, a named pipe. A schema that cannot be read or is no JSON Schema is yours to report. If that should be found before a run, the place is a later task of this crate, with the same open and the same bound.
- **202 (hooks and notifications).** Put the commands of the workflow before the default commands of the space in an extended notification list (D7, K1); otherwise the key of a command in a report differs from its key in a run. A `./` working directory of a default command is relative to the source of the workflow (134 A21).
- **231 (the system space).** `names` for the system space is `UnknownSpace` (132). Layer 2 reports that only for a workflow that names a secret (N3).
- **300 (assembly).** The handler of `workflow_check` is: the guard, the names, `check_file`, then the probes of 223; it replaces the stub of 156. The rule of the thread binds you in two places: do not lower the stack of the blocking pool (T1), and end the runtime without waiting for its blocking threads (T3). Log nothing of a workflow text.
- **152, 153 (CLI and MCP).** A report is printed with the `Display` of its findings and the folder of every command: this is where “pero check … show[s] the full path each step resolved to” (concept, “Spaces and sources”). The messages hold no control character and no format character that reorders text (F4). `CheckedCommand.workdir` is a path as it is: it holds a control character only when the `source_root` of the request held one, since the apps roots and a working directory cannot (130 D9; 134 L1), and it can hold a format character wherever a path can. Escape both when it is printed. In an answer whose findings were cut, which the message M19 shows, a command can stand without a folder and without a finding of its own (K2): print the folder as not known.
- **161 (the dashboard).** Nothing: the dashboard is read-only and cannot call the check (016 A25). The folder that a step ran in comes from the step state, not from this layer.
- **302 and 232 (the README and installation).** What a person must know: what the check covers and what it does not (section 7); that a script is run as `./name` and needs the execute permission; that a hook without a `workdir` runs in the first apps root that exists, which is the one of the space when it has one (section 9); that `command` or `exec` in front of the first word is the way out in three cases: a builtin of an unusual `/bin/sh` (D15), a shell of BusyBox that is built to run its applets without `PATH`, and a program that is there only later, for example one that an earlier step builds; that a deploy installs first and then pulls and reloads, because a file that the periodic check rejected for a program that was not there yet stays rejected until a reload (the note for 222, point 4); that `pero install` writes the `PATH` that this layer looks in.
- **The main session.** Section 12 agrees with the board after design review 1: 117 (after 110, 112 and 113), 223, 222 with 117, 300 with 223, the wording task 025 with the clause for 016 B27, and the wrapper follow-up after 123. The acceptance test author adds the line in `tests/acceptance/Cargo.toml`.

## 14. Assumptions

Each is recorded in `docs/open-questions.md` under `## 220-preflight-layers`. Those marked “for the person” change what a user sees.

- A1. “The program of a command” is the first word of the command line, and only when it plainly names a program (P2, P3). Nothing else of a command is judged.
- A2, for the person. A program is found when it is a regular file with at least one execute permission, links followed: in a folder of `PATH` for a word without `/`, under the working directory for a word with `/`, and as written for an absolute path. A bare word that is in no folder of `PATH` while the working directory holds a file of that name with an execute permission is reported with the advice to write `./` in front of it.
- A3. The shell words of section 5.3 are never looked up. A `/bin/sh` with a builtin outside the list needs `command` in front of it.
- A4. “The script of every hook exists” (concept, “Workflow hooks”) is the same check as A2 for the first word of the hook, such as `./archive_files.sh`. A script that is the argument of an interpreter is not looked for.
- A5, for the person. Layer 2 checks the program of `probe` too, so the gate and `pero apply` reject a file whose probe names a program that is not there.
- A6, for the person. The default notifications of a space are checked with every workflow that extends them, and a fault of one fails each such workflow.
- A7. In an extended notification list the commands of the workflow come first, then those of the space.
- A8, for the person. `check.file` and `check.schema` are relative paths without a `..` component and without a control character, by the rules that 134 has for a working directory; layer 1 lets a control character other than NUL pass (101 A4). A schema outside the working directory of its step is reached through a link, not through `..` or an absolute path.
- A9. A schema file exists when a regular file is at its path under the resolved working directory. It is not opened.
- A10. When the names of the secrets cannot be read, the report has one finding with the reason, and only when a command names a secret.
- A11. A command whose working directory names no folder gets no finding about its programs and its schema file.
- A12. A command that names the secret `PATH` gets no lookup of a bare program word.
- A13. At most 100 findings and one about the cut; a message has at most 303 characters, and a control character, U+2028, U+2029 and a format character that reorders text (U+202A to U+202E, U+2066 to U+2069) are replaced by U+FFFD in it.
- A14, for the person. A finding about a program fails the check like every other finding, also at the gate. The contract has no warning.
- A15. Layer 2 follows links, as 134 does, and looks at an absolute program path as it is written. It reads only the kind and the mode of what a path names.
- A16. The probes (section 8), for the person: 30 seconds for one probe, 5 seconds after the termination signal, 5 minutes for all probes of a check; one after the other; a member may run them; the last line of output is quoted in the finding; a probe gets the parameters with their defaults, and which variables of a run it gets is decided by 223 with 200 (L4). The recommendation on who may run them: keep the level member, as the concept and 016 have it, and log every check that starts a probe (L2). Whoever wants less chooses between probes for an administrator only and probes for the accepted copy of a workflow only; both change the concept, and A17 would follow the choice.
- A17, for the person. Layer 2 looks at whatever the source root of a request and an absolute program word name, and restricts no path beyond what 134 and S1 refuse. So a member of a space learns through a check whether a path exists, its kind, whether it has an execute permission and whether the user of the daemon may enter a folder, for everything the user of the daemon can look at; and through M3 the name of the parent space and the path of its secrets file when the names cannot be read (D20). At a reload the paths are chosen by whoever writes to the repository, and who may read the findings of a rejected file is decided by 023 and 222.

## 15. Cost

Measured with the prototype of the design on the design machine (macOS, a local disk, a release build; `notes.md`). These are not limits of a test.

- **One check on an idle daemon.** Layer 2 for a workflow of 5 steps that share a working directory and a program, each with a probe and a result check: about 30 microseconds and 22 questions in the prototype, which asks about a bare word once for every folder it is used in. Layers 1 and 2 for its file: about 80 microseconds, most of it reading the YAML.
- **The gate after a pull.** 100 such files, layers 1 and 2: about 8 milliseconds, of which layer 2 is 3. A workflow of 1,000 steps that share one program, against a `PATH` of two folders, layer 2: about 3.5 milliseconds.
- **How the questions grow.** With the commands times the entries of `PATH`: a word without `/` that is in the last entry, or in none, costs one question for every entry. Layer 1 accepts at most 1,000 steps and 100 commands in each of the five lists (101), so one file has at most 2,000 program words of steps and 500 of list commands, and those of the default notifications of the space. Measured: 1,000 steps whose `run` and `probe` each start with a word of their own, against a `PATH` of 30 folders, ask 60,000 questions about the entries, and 2,000 more when no folder holds the words. That takes about 90 milliseconds in a release build and about 110 in a debug build, with everything in the cache of the system, whether the programs are in the last folder or in none: about 1.5 microseconds for a question. On a network volume a question is a round trip, and on a volume that hangs it does not return. `pero install` writes the whole `PATH` of a user into the configuration, so 30 entries are an ordinary value. This is why every call runs on a blocking thread (section 13, “The thread of a call”).
- **The questions.** For one command: at most one for every root of the lookup and one more for the root that is found (134 L11); for each of `run` and `probe`, one for a word with `/`, and for a bare word at most one for every entry of `PATH` and one more when it is found nowhere; one for a schema file. An implementation may ask less by remembering, within one call, what a bare word or a working directory gave for the same folder; it must not remember anything after the call (G3).
- **Memory.** The answer is owned by the caller: one `CheckedCommand` for every command and at most 101 findings of at most 303 characters. The crate keeps nothing: no cache, no `static`, no thread.

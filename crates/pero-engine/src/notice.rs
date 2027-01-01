//! The default `failed` notification of a space for something that is no run.
//!
//! [`Engine::notify_failed`] runs the default `failed` commands of a space, one at a time,
//! each through the wrapper in a place of the command store. Nothing is kept: no run, no
//! marker, no state and no output. The gate and the run history are not asked.

use std::collections::BTreeMap;
use std::rc::Rc;

use pero_config::SecretProvider;
use pero_contracts::state::{Attempt, CommandList, StepKey};
use pero_contracts::workflow::{DEFAULT_GRACE, Hook};
use pero_contracts::{Duration, RunId, SharedClock, SpaceName, WorkflowName};
use pero_state::{CommandError, CommandFiles, CommandStore};

use crate::attempt::{open, record_lost, record_result, record_start_failure};
use crate::engine::Engine;
use crate::environment::{base_environment, error_line, is_reserved, one_line};
use crate::error::{DETAIL_BAD_RESULT, DETAIL_NO_RESULT, StepStartError};
use crate::launch::{StartedAttempt, StepLaunch, StepLauncher};

/// How many command ids one command of a notice tries.
pub const NOTICE_ID_TRIES: u32 = 16;

/// The largest number of bytes of the text in `PERO_MESSAGE`.
pub const NOTICE_TEXT_MAX: usize = 4096;

/// What ends a text that was cut.
const CUT_MARK: &str = "...";

/// Something that is no run and that a space is to be told of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    space: SpaceName,
    text: String,
    entropy: u32,
    workflow: Option<WorkflowName>,
    source_root: Option<String>,
}

impl Notice {
    /// `space` is the space whose default `failed` commands run. `text` says what happened;
    /// the caller makes it, and it holds no secret value. `entropy` is a fresh random value
    /// (`getrandom`), from which the ids of the places are made.
    pub fn new(space: SpaceName, text: impl Into<String>, entropy: u32) -> Notice {
        Notice {
            space,
            text: text.into(),
            entropy,
            workflow: None,
            source_root: None,
        }
    }

    /// The workflow that the notice is about. Without it `PERO_WORKFLOW` is the empty text.
    /// The last call wins.
    pub fn workflow(mut self, workflow: WorkflowName) -> Notice {
        self.workflow = Some(workflow);
        self
    }

    /// The source root for a command whose working directory starts with `./`. Without it
    /// such a command does not start. The last call wins.
    pub fn source_root(mut self, root: impl Into<String>) -> Notice {
        self.source_root = Some(root.into());
        self
    }
}

/// What became of the commands of one notice.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeReport {
    /// One entry for every command of the list, in the order of the list.
    pub commands: Vec<NoticeCommand>,
}

impl NoticeReport {
    /// A report with these commands.
    pub fn new(commands: Vec<NoticeCommand>) -> NoticeReport {
        NoticeReport { commands }
    }
}

/// How one command of a notice ended.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeCommand {
    /// `StepKey::Entry { list: CommandList::NotifyFailed, index }`.
    pub key: StepKey,
    /// The one attempt of the command, as a run would have recorded it. It is written nowhere.
    pub attempt: Attempt,
}

impl NoticeCommand {
    /// The end of the command with this key.
    pub fn new(key: StepKey, attempt: Attempt) -> NoticeCommand {
        NoticeCommand { key, attempt }
    }

    /// Whether the attempt has no reason.
    pub fn succeeded(&self) -> bool {
        self.attempt.reason.is_none()
    }
}

/// Why a notice gave no report.
#[derive(Debug, thiserror::Error)]
pub enum NoticeError {
    /// The configuration has no space of this name. Nothing ran.
    #[error("the space {space} is not known")]
    UnknownSpace {
        /// The space that was asked for.
        space: SpaceName,
    },
    /// The task of the notice ended without an answer: it panicked, or the runtime was dropped.
    #[error("the task of the notification of the space {space} ended without an answer")]
    Gone {
        /// The space of the notice.
        space: SpaceName,
    },
}

/// What can go wrong with one command of a notice beyond what a command of a run knows
/// (`StepStartError`). It is never returned: `error_line` of it is in the `detail` of the
/// attempt.
#[derive(Debug, thiserror::Error)]
pub enum NoticeCommandError {
    /// The store made no place for the command.
    #[error("cannot make the place of the command")]
    Place(#[source] Box<CommandError>),
    /// Every command id that was tried is taken.
    #[error("no free command id after {tried} tries")]
    IdsTaken {
        /// How many ids were tried: `NOTICE_ID_TRIES`.
        tried: u32,
    },
    /// The result in the place names another command or another attempt.
    #[error("the result is of the command {step}, attempt {attempt}")]
    ForeignResult {
        /// The command that the result names.
        step: StepKey,
        /// The attempt that the result names.
        attempt: u32,
    },
}

/// The environment of a command of a notice, without its secrets: `base_environment` and
/// four variables more.
///
/// These are `PERO_SPACE`, `PERO_WORKFLOW` (the empty text for `None`), `PERO_EVENT`
/// (`notify_failed`) and `PERO_MESSAGE`: the text with every control character replaced by
/// U+FFFD, cut to `NOTICE_TEXT_MAX` bytes between two characters, with `...` at the end of
/// a text that was cut. No variable of a run is set.
pub fn notice_environment(
    path: &str,
    vars: &BTreeMap<String, String>,
    space: &SpaceName,
    workflow: Option<&WorkflowName>,
    text: &str,
) -> BTreeMap<String, String> {
    let mut env = base_environment(path, vars);
    env.insert("PERO_SPACE".to_owned(), space.to_string());
    env.insert(
        "PERO_WORKFLOW".to_owned(),
        workflow.map_or_else(String::new, ToString::to_string),
    );
    env.insert(
        "PERO_EVENT".to_owned(),
        CommandList::NotifyFailed.to_string(),
    );
    env.insert("PERO_MESSAGE".to_owned(), message(text));
    env
}

/// The line of a text, cut to `NOTICE_TEXT_MAX` bytes. The length is that of the line, so
/// of the text after its control characters were replaced.
fn message(text: &str) -> String {
    let mut line = one_line(text);
    if line.len() <= NOTICE_TEXT_MAX {
        return line;
    }
    let mut end = NOTICE_TEXT_MAX.saturating_sub(CUT_MARK.len());
    while !line.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    line.truncate(end);
    line.push_str(CUT_MARK);
    line
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: CommandStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    /// Runs the default `failed` commands of a space for something that is no run, one at a
    /// time, and answers when the last of them has ended. Must be called on the local runtime.
    ///
    /// Nothing is kept: no run, no state and no output. A caller that must not wait starts
    /// the call in a task of its own; a call that is dropped after its first poll still runs
    /// every command to its end.
    pub async fn notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError> {
        // Every member is named and there is no `..`: a task that gives the engine one more
        // collaborator does not compile until it has been here, and it then adds the type
        // parameter of that collaborator to this `impl` block.
        let Engine {
            store,
            spaces,
            secrets,
            launcher,
            gate: _,
            history: _,
            checker: _,
            clock,
            settings,
            held: _,
        } = self;

        let Some(space) = spaces.get(&notice.space) else {
            return Err(NoticeError::UnknownSpace {
                space: notice.space,
            });
        };
        // The list is read once, here.
        let list: Vec<Hook> = space.notify_failed().to_vec();
        if list.is_empty() {
            return Ok(NoticeReport::new(Vec::new()));
        }

        let vars: BTreeMap<String, String> = space
            .vars()
            .iter()
            .map(|(key, value)| (key.as_str().to_owned(), value.clone()))
            .collect();
        let env = notice_environment(
            &settings.path,
            &vars,
            &notice.space,
            notice.workflow.as_ref(),
            &notice.text,
        );
        let told = match &notice.workflow {
            Some(workflow) => format!("the space {}, workflow {workflow}", notice.space),
            None => format!("the space {}", notice.space),
        };
        log::info!(
            "notification without a run in {told}: {} commands",
            list.len()
        );

        // The task gets clones of the members that it uses and not the engine itself, so it
        // asks nothing of the gate, of the history and of the checker.
        let call = Call {
            store: Rc::clone(store),
            secrets: Rc::clone(secrets),
            launcher: Rc::clone(launcher),
            clock: SharedClock::clone(clock),
            space: notice.space.clone(),
            told,
            apps_roots: space.apps_roots().to_vec(),
            source_root: notice.source_root,
            env,
            entropy: notice.entropy,
            made: 0,
        };
        let task = tokio::task::spawn_local(call.run(list));
        match task.await {
            Ok(report) => Ok(report),
            // The task panicked, or the runtime was dropped under it.
            Err(_) => Err(NoticeError::Gone {
                space: notice.space,
            }),
        }
    }
}

/// What a command needs for its place, when its first three checks have passed.
struct Checked {
    timeout: Duration,
    workdir: String,
}

/// One call of `notify_failed`, as its task holds it.
pub(crate) struct Call<S, P, L> {
    pub(crate) store: Rc<S>,
    pub(crate) secrets: Rc<P>,
    pub(crate) launcher: Rc<L>,
    pub(crate) clock: SharedClock,
    /// The space of the notice.
    pub(crate) space: SpaceName,
    /// The space, and the workflow when the notice names one, as the lines of the log name
    /// them.
    pub(crate) told: String,
    /// `Space::apps_roots()` of the space.
    pub(crate) apps_roots: Vec<String>,
    /// The source root of the notice.
    pub(crate) source_root: Option<String>,
    /// The environment of every command, without its secrets.
    pub(crate) env: BTreeMap<String, String>,
    /// The entropy of the notice.
    pub(crate) entropy: u32,
    /// How many ids the call has made.
    pub(crate) made: u32,
}

impl<S, P, L> Call<S, P, L>
where
    S: CommandStore,
    P: SecretProvider,
    L: StepLauncher,
{
    /// Runs the commands of the list one at a time, whatever the end of each was.
    async fn run(mut self, list: Vec<Hook>) -> NoticeReport {
        let mut commands = Vec::with_capacity(list.len());
        for (index, hook) in (0u32..).zip(&list) {
            commands.push(self.command(index, hook).await);
        }
        NoticeReport::new(commands)
    }

    /// Runs the command at `index` of the list to its end: the checks of a start, the
    /// place, the launch, the wait, the one read of the result and the one removal of the
    /// place.
    pub(crate) async fn command(&mut self, index: u32, hook: &Hook) -> NoticeCommand {
        let key = StepKey::Entry {
            list: CommandList::NotifyFailed,
            index,
        };
        let mut attempt = open(1, self.clock.now());

        match self.check(&key, hook).await {
            Err(error) => record_start_failure(&mut attempt, error_line(&error)),
            Ok(checked) => match self.place().await {
                Err(error) => {
                    record_start_failure(&mut attempt, error_line(&error));
                }
                Ok((id, files)) => {
                    self.in_place(&key, hook, checked, &id, files, &mut attempt)
                        .await;
                    // The one removal of the place, on every path.
                    if let Err(error) = self.store.remove_command(&id).await {
                        log::warn!(
                            "notification without a run in the space {}: cannot remove the place of the command {id}: {}",
                            self.space,
                            error_line(&error)
                        );
                    }
                }
            },
        }

        if let Some(reason) = attempt.reason {
            match &attempt.detail {
                Some(detail) => log::warn!(
                    "notification without a run in {}: the command {key} ended with {reason}: {detail}",
                    self.told
                ),
                None => log::warn!(
                    "notification without a run in {}: the command {key} ended with {reason}",
                    self.told
                ),
            }
        }
        NoticeCommand::new(key, attempt)
    }

    /// The first three checks of a start: the timeout, the names of the secrets and the
    /// working directory.
    async fn check(&self, key: &StepKey, hook: &Hook) -> Result<Checked, StepStartError> {
        let Some(timeout) = hook.timeout else {
            return Err(StepStartError::NoTimeout { step: key.clone() });
        };
        if let Some(name) = hook.secrets.iter().find(|name| is_reserved(name.as_str())) {
            return Err(StepStartError::ReservedSecret { name: name.clone() });
        }

        // The lookup blocks its thread, so it never runs on the thread of the runtime.
        let workdir = hook.workdir.clone();
        let apps_roots = self.apps_roots.clone();
        let source_root = self.source_root.clone();
        let lookup = tokio::task::spawn_blocking(move || {
            pero_config::resolve_workdir(workdir.as_deref(), &apps_roots, source_root.as_deref())
        });
        match lookup.await {
            Ok(Ok(workdir)) => Ok(Checked { timeout, workdir }),
            Ok(Err(error)) => Err(StepStartError::Workdir(Box::new(error))),
            Err(_) => Err(StepStartError::WorkdirLookup),
        }
    }

    /// The fourth check: the place of one command, with the next id of the call that is
    /// free. Every id that is made is counted, whatever the store answered.
    async fn place(&mut self) -> Result<(RunId, CommandFiles), NoticeCommandError> {
        for _ in 0..NOTICE_ID_TRIES {
            let id = RunId::new(self.clock.now(), self.entropy.wrapping_add(self.made));
            self.made = self.made.wrapping_add(1);
            match self.store.create_command(&id).await {
                Ok(files) => return Ok((id, files)),
                Err(CommandError::IdTaken { .. }) => {}
                Err(error) => return Err(NoticeCommandError::Place(Box::new(error))),
            }
        }
        Err(NoticeCommandError::IdsTaken {
            tried: NOTICE_ID_TRIES,
        })
    }

    /// Everything of a command between the making of its place and its removal: the
    /// secrets, the launch, the wait and the one read of the result. It fills `attempt`.
    async fn in_place(
        &self,
        key: &StepKey,
        hook: &Hook,
        checked: Checked,
        id: &RunId,
        files: CommandFiles,
        attempt: &mut Attempt,
    ) {
        let launch = match self.launch(key, hook, checked, id, files).await {
            Ok(launch) => launch,
            Err(error) => {
                record_start_failure(attempt, error_line(&error));
                return;
            }
        };
        let started = match self.launcher.start(launch).await {
            Ok(started) => started,
            Err(source) => {
                let error = StepStartError::Launch(Box::new(source));
                record_start_failure(attempt, error_line(&error));
                return;
            }
        };
        attempt.process = started.process().cloned();

        if let Err(error) = started.wait().await {
            log::warn!(
                "notification without a run in the space {}: the wait for the wrapper of the command {key} failed, the result decides: {}",
                self.space,
                error_line(&error)
            );
        }

        // The result is read once and decides.
        let read = self.store.command_result(id).await;
        let found_at = self.clock.now();
        match read {
            Ok(Some(result)) if result.step == *key && result.attempt == attempt.number => {
                record_result(attempt, &result);
            }
            Ok(Some(result)) => {
                let error = NoticeCommandError::ForeignResult {
                    step: result.step,
                    attempt: result.attempt,
                };
                let line = error_line(&error);
                record_lost(attempt, found_at, format!("{DETAIL_BAD_RESULT}{line}"));
            }
            Ok(None) => record_lost(attempt, found_at, DETAIL_NO_RESULT.to_owned()),
            Err(error) => {
                let line = error_line(&error);
                record_lost(attempt, found_at, format!("{DETAIL_BAD_RESULT}{line}"));
            }
        }
    }

    /// The fifth check, the secrets, and the launch of the command. The values of the
    /// secrets go into the launch and nowhere else.
    async fn launch(
        &self,
        key: &StepKey,
        hook: &Hook,
        checked: Checked,
        id: &RunId,
        files: CommandFiles,
    ) -> Result<StepLaunch, StepStartError> {
        let mut env = self.env.clone();
        let mut mask = Vec::new();
        if !hook.secrets.is_empty() {
            let fetched = self
                .secrets
                .fetch(&self.space, &hook.secrets)
                .await
                .map_err(|error| StepStartError::Secrets(Box::new(error)))?;
            for (name, value) in &fetched {
                env.insert(name.as_str().to_owned(), value.expose().to_owned());
                mask.push(value.expose().to_owned());
            }
        }
        Ok(StepLaunch {
            run_id: id.clone(),
            step: key.clone(),
            attempt: 1,
            command: hook.run.clone(),
            workdir: checked.workdir,
            env,
            timeout: Some(checked.timeout),
            grace: DEFAULT_GRACE,
            result_file: files.result_file,
            log_file: files.log_file,
            mask,
        })
    }
}

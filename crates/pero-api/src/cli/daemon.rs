//! The commands of the daemon group: `pero status`, `pero reload`, `pero secrets` and
//! `pero vars` (152-cli, sections 5.5 to 5.7).

use std::fmt::Write as _;
use std::io::Write;

use pero_contracts::SpaceName;
use pero_contracts::api::{
    AccessLevel, DaemonReloadRequest, DaemonReloadResponse, DaemonStatus, DaemonStatusRequest,
    ManagedBy, ReloadOutcome, ReloadedFile, SecretNamesRequest, SpaceVarsRequest,
};

use super::text::{json_line, safe_text, table};
use super::{CliError, OutputArgs, ask, emit};
use crate::client::Client;

/// The arguments of `pero status`.
#[derive(Debug, Clone, Default, PartialEq, Eq, clap::Args)]
pub struct StatusArgs {
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero reload`.
#[derive(Debug, Clone, Default, PartialEq, Eq, clap::Args)]
pub struct ReloadArgs {
    /// Only this space. Without it: every space in which you are a member.
    pub space: Option<SpaceName>,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero secrets`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct SecretsArgs {
    /// The space.
    pub space: SpaceName,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero vars`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct VarsArgs {
    /// The space.
    pub space: SpaceName,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The command `pero status`: the version of the daemon, its load, and the spaces that the
/// caller sees with their pools.
pub async fn status(
    args: StatusArgs,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let answer = ask(client, &DaemonStatusRequest {}).await?;
    let text = if args.output.json {
        json_line::<DaemonStatusRequest>(&answer)?
    } else {
        status_text(&answer)
    };
    emit(out, &text)
}

/// The text of `pero status` for a person.
fn status_text(answer: &DaemonStatus) -> String {
    let mut text = String::new();
    // Writing to a `String` does not fail.
    let _ = writeln!(text, "daemon version {}", safe_text(&answer.version));
    let _ = writeln!(
        text,
        "steps: limit {}, running {}, waiting {}",
        answer.steps.limit, answer.steps.running, answer.steps.waiting
    );
    if answer.spaces.is_empty() {
        text.push_str("spaces: none\n");
        return text;
    }

    let spaces: Vec<Vec<String>> = answer
        .spaces
        .iter()
        .map(|space| {
            vec![
                space.space.to_string(),
                space.level.as_str().to_owned(),
                space.managed_by.as_str().to_owned(),
                space
                    .parent
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), ToString::to_string),
                safe_text(&space.timezone),
                if space.schedules_on { "on" } else { "off" }.to_owned(),
            ]
        })
        .collect();
    text.push('\n');
    table(
        &mut text,
        &[
            "SPACE",
            "LEVEL",
            "MANAGED BY",
            "PARENT",
            "TIMEZONE",
            "SCHEDULES",
        ],
        &spaces,
    );

    // The pools of a space are a map by name, so they come in the order of their names.
    let pools: Vec<Vec<String>> = answer
        .spaces
        .iter()
        .flat_map(|space| {
            space.pools.iter().map(|(pool, load)| {
                vec![
                    space.space.to_string(),
                    pool.to_string(),
                    load.limit.to_string(),
                    load.running.to_string(),
                    load.waiting.to_string(),
                ]
            })
        })
        .collect();
    if !pools.is_empty() {
        text.push('\n');
        table(
            &mut text,
            &["SPACE", "POOL", "LIMIT", "RUNNING", "WAITING"],
            &pools,
        );
    }
    text
}

/// The command `pero secrets`: the names of the secrets that a step of the space may name.
/// No value of a secret is in the answer.
pub async fn secrets(
    args: SecretsArgs,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let answer = ask(client, &SecretNamesRequest { space: args.space }).await?;
    let text = if args.output.json {
        json_line::<SecretNamesRequest>(&answer)?
    } else {
        let mut text = String::new();
        for name in &answer.secrets {
            // Writing to a `String` does not fail.
            let _ = writeln!(text, "{name}");
        }
        text
    };
    emit(out, &text)
}

/// The command `pero vars`: the variables of a space, one `NAME=value` on a line.
pub async fn vars(args: VarsArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError> {
    let answer = ask(client, &SpaceVarsRequest { space: args.space }).await?;
    let text = if args.output.json {
        json_line::<SpaceVarsRequest>(&answer)?
    } else {
        let mut text = String::new();
        for (name, value) in &answer.vars {
            // Writing to a `String` does not fail.
            let _ = writeln!(text, "{name}={}", safe_text(value));
        }
        text
    };
    emit(out, &text)
}

/// The command `pero reload`: makes the daemon read the workflow files of folder-managed
/// spaces now, and writes what it did with each.
///
/// It fails with `CliError::Rejected`, after it has written its output, exactly when an entry
/// of the answer is `rejected`.
pub async fn reload(
    args: ReloadArgs,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let request = DaemonReloadRequest {
        space: args.space.clone(),
    };
    let answer = ask(client, &request).await?;
    let text = if args.output.json {
        json_line::<DaemonReloadRequest>(&answer)?
    } else if answer.files.is_empty() {
        // An answer without entries reads as "everything is accepted", which is wrong when
        // no space was reloaded: the status says which of the two it is.
        let status = ask(client, &DaemonStatusRequest {}).await?;
        nothing_reloaded_text(&status, args.space.as_ref())
    } else {
        reload_text(&answer)
    };
    emit(out, &text)?;

    let rejected = count(&answer, ReloadOutcome::Rejected);
    if rejected > 0 {
        return Err(CliError::Rejected {
            rejected,
            entries: answer.files.len(),
        });
    }
    Ok(())
}

/// How many entries of the answer have this outcome.
fn count(answer: &DaemonReloadResponse, outcome: ReloadOutcome) -> usize {
    answer
        .files
        .iter()
        .filter(|entry| entry.outcome == outcome)
        .count()
}

/// The text of `pero reload` for a person, for an answer with entries: the entries in the
/// order of the answer, each with its findings, and the line of the three counts.
fn reload_text(answer: &DaemonReloadResponse) -> String {
    let mut text = String::new();
    for entry in &answer.files {
        // Writing to a `String` does not fail.
        let _ = write!(
            text,
            "{:<8}  {}  {}",
            entry.outcome.as_str(),
            entry.space,
            // Never an empty path: an entry without a file says so, whatever its outcome.
            entry
                .file
                .as_deref()
                .map_or_else(|| "(no file)".to_owned(), safe_text),
        );
        let tail = tail_of(entry);
        if !tail.is_empty() {
            let _ = write!(text, "  {}", tail.join(", "));
        }
        text.push('\n');
        for finding in &entry.findings {
            let _ = writeln!(text, "    {}", safe_text(&finding.to_string()));
        }
    }
    let _ = writeln!(
        text,
        "{} accepted, {} rejected, {} removed",
        count(answer, ReloadOutcome::Accepted),
        count(answer, ReloadOutcome::Rejected),
        count(answer, ReloadOutcome::Removed),
    );
    text
}

/// The parts behind the place of an entry: the workflow, and what is known of its version.
fn tail_of(entry: &ReloadedFile) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(workflow) = &entry.workflow {
        parts.push(format!("workflow {workflow}"));
    }
    match (entry.outcome, entry.version) {
        (ReloadOutcome::Accepted, Some(version)) => parts.push(format!("version {version}")),
        (ReloadOutcome::Rejected, Some(version)) => {
            parts.push(format!("version {version} stays"));
        }
        (ReloadOutcome::Removed, Some(version)) => parts.push(format!("last version {version}")),
        (ReloadOutcome::Rejected, None) if entry.workflow.is_some() => {
            parts.push("no accepted version".to_owned());
        }
        (_, None) => {}
    }
    parts
}

/// The one line of a reload whose answer has no entry. `named` is the space of the command.
fn nothing_reloaded_text(status: &DaemonStatus, named: Option<&SpaceName>) -> String {
    // A reload reads the spaces that are managed through their folder and in which the
    // caller is at least a member; a command that named a space reloaded that one alone.
    let reloaded = status.spaces.iter().any(|space| {
        space.managed_by == ManagedBy::Folder
            && matches!(
                space.level,
                AccessLevel::Member | AccessLevel::Administrator
            )
            && named.is_none_or(|name| *name == space.space)
    });
    match (reloaded, named) {
        (true, _) => {
            "nothing changed: every workflow file of the reloaded spaces is accepted as it is\n"
                .to_owned()
        }
        (false, Some(space)) => format!(
            "no space was reloaded: the space {space} is not managed through its folder\n"
        ),
        (false, None) => {
            "no space was reloaded: you are a member of no space that is managed through its folder\n"
                .to_owned()
        }
    }
}

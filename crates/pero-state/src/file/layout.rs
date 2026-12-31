//! Every path below the data root, and the names of a marker, of an accepted copy and of an
//! audit record. No other module builds a path.
//!
//! The place of a command without a run is `commands/<command id>`, and its parked name is
//! `commands/.<command id>.removed`: a command id is a `RunId`, so the name functions of a
//! run folder and of its parked name are the ones of a place too.

use pero_contracts::api::RunRef;
use pero_contracts::state::StepKey;
use pero_contracts::{RunId, SpaceName, WorkflowName};

/// The folder of the markers, directly below the data root.
const ACTIVE: &str = "active";
/// The folder of the runs, directly below the data root.
const RUNS: &str = "runs";
/// The folder of what the daemon keeps per workflow, directly below the data root.
const WORKFLOWS: &str = "workflows";
/// The folder of the places of the commands without a run, directly below the data root.
const COMMANDS: &str = "commands";
/// The step result in the place of a command, as the wrapper is told to name it.
const COMMAND_RESULT: &str = "result.json";
/// The log in the place of a command, as the wrapper is told to name it.
const COMMAND_LOG: &str = "output.log";
/// The folder of the audit records, in the folder of a workflow.
const AUDIT: &str = "audit";
/// What ends the name of a marker.
const MARKER_SUFFIX: &str = ".json";
/// What ends the parked name of a run folder, after the dot and the run id.
const PARKED_SUFFIX: &str = ".removed";
/// What ends a temporary name: the one `pero_platform::write_atomic` writes through is a
/// dot, the name of the file and this.
const TEMPORARY_SUFFIX: &str = ".tmp";
/// What starts and what ends a log name, around the number of the attempt.
const LOG_PREFIX: &str = "attempt-";
const LOG_SUFFIX: &str = ".log";

/// The places below one data root.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    /// The data root without the slashes that ended it; `/` for the root of the file system.
    root: String,
}

impl Layout {
    /// The layout below `root`, which starts with a slash.
    pub(crate) fn new(root: &str) -> Layout {
        let trimmed = root.trim_end_matches('/');
        Layout {
            root: if trimmed.is_empty() { "/" } else { trimmed }.to_owned(),
        }
    }

    /// The data root.
    pub(crate) fn root(&self) -> &str {
        &self.root
    }

    /// The path of `rest` below the data root, with one slash between the two.
    fn below(&self, rest: &str) -> String {
        if self.root == "/" {
            format!("/{rest}")
        } else {
            format!("{}/{rest}", self.root)
        }
    }

    /// `<root>/active`.
    pub(crate) fn active_dir(&self) -> String {
        self.below(ACTIVE)
    }

    /// `<root>/active/<space>.<workflow>.<run id>.json`.
    pub(crate) fn marker(&self, run: &RunRef) -> String {
        self.below(&format!("{ACTIVE}/{}", marker_name(run)))
    }

    /// `<root>/runs`.
    pub(crate) fn runs_dir(&self) -> String {
        self.below(RUNS)
    }

    /// `<root>/runs/<space>`: one folder per workflow of the space that has runs.
    pub(crate) fn runs_space_dir(&self, space: &SpaceName) -> String {
        self.below(&format!("{RUNS}/{space}"))
    }

    /// `<root>/runs/<space>/<workflow>`, from the two names.
    pub(crate) fn runs_workflow_dir(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        self.below(&format!("{RUNS}/{space}/{workflow}"))
    }

    /// `<root>/runs/<space>/<workflow>`.
    pub(crate) fn workflow_dir(&self, run: &RunRef) -> String {
        self.below(&format!("{RUNS}/{}/{}", run.space, run.workflow))
    }

    /// `<root>/runs/<space>/<workflow>/<run id>`.
    pub(crate) fn run_dir(&self, run: &RunRef) -> String {
        self.below(&format!(
            "{RUNS}/{}/{}/{}",
            run.space, run.workflow, run.run_id
        ))
    }

    /// `<root>/runs/<space>/<workflow>/.<run id>.removed`: where the folder of a run is
    /// moved before it is removed.
    pub(crate) fn parked_dir(&self, run: &RunRef) -> String {
        format!("{}/{}", self.workflow_dir(run), parked_name(&run.run_id))
    }

    /// The workflow copy of a run.
    pub(crate) fn workflow_copy(&self, run: &RunRef) -> String {
        format!("{}/workflow.yaml", self.run_dir(run))
    }

    /// The run context of a run.
    pub(crate) fn context_file(&self, run: &RunRef) -> String {
        format!("{}/context.json", self.run_dir(run))
    }

    /// The run state of a run.
    pub(crate) fn run_state(&self, run: &RunRef) -> String {
        format!("{}/run.json", self.run_dir(run))
    }

    /// The folder that holds one folder per command of a run.
    pub(crate) fn steps_dir(&self, run: &RunRef) -> String {
        format!("{}/steps", self.run_dir(run))
    }

    /// The folder of one command of a run.
    pub(crate) fn step_dir(&self, run: &RunRef, step: &StepKey) -> String {
        format!("{}/{step}", self.steps_dir(run))
    }

    /// The state of one command of a run.
    pub(crate) fn step_state(&self, run: &RunRef, step: &StepKey) -> String {
        format!("{}/state.json", self.step_dir(run, step))
    }

    /// The output folder of one command of a run.
    pub(crate) fn output_dir(&self, run: &RunRef, step: &StepKey) -> String {
        format!("{}/output", self.step_dir(run, step))
    }

    /// The step result of one attempt of a command.
    pub(crate) fn result_file(&self, run: &RunRef, step: &StepKey, attempt: u32) -> String {
        format!("{}/attempt-{attempt}.result.json", self.step_dir(run, step))
    }

    /// The log of one attempt of a command.
    pub(crate) fn log_file(&self, run: &RunRef, step: &StepKey, attempt: u32) -> String {
        format!("{}/attempt-{attempt}.log", self.step_dir(run, step))
    }

    /// `<root>/commands`: one folder per command without a run.
    pub(crate) fn commands_dir(&self) -> String {
        self.below(COMMANDS)
    }

    /// `<root>/commands/<command id>`: the place of a command without a run.
    pub(crate) fn command_dir(&self, command: &RunId) -> String {
        self.below(&format!("{COMMANDS}/{command}"))
    }

    /// `<root>/commands/<command id>/result.json`: the step result of the command.
    pub(crate) fn command_result(&self, command: &RunId) -> String {
        format!("{}/{COMMAND_RESULT}", self.command_dir(command))
    }

    /// `<root>/commands/<command id>/output.log`: the log of the command.
    pub(crate) fn command_log(&self, command: &RunId) -> String {
        format!("{}/{COMMAND_LOG}", self.command_dir(command))
    }

    /// `<root>/commands/.<command id>.removed`: where the place of a command is moved
    /// before it is removed.
    pub(crate) fn command_parked(&self, command: &RunId) -> String {
        self.below(&format!("{COMMANDS}/{}", parked_name(command)))
    }

    /// `<root>/workflows/<space>`: one folder per workflow of the space.
    pub(crate) fn kept_space_dir(&self, space: &SpaceName) -> String {
        self.below(&format!("{WORKFLOWS}/{space}"))
    }

    /// `<root>/workflows/<space>/<workflow>`: everything the daemon keeps for a workflow.
    pub(crate) fn kept_dir(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        self.below(&format!("{WORKFLOWS}/{space}/{workflow}"))
    }

    /// The record of a workflow. The workflow exists exactly when something is here.
    pub(crate) fn accepted_record(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        format!("{}/accepted.json", self.kept_dir(space, workflow))
    }

    /// The accepted copy of one version of a workflow.
    pub(crate) fn accepted_copy(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        version: u32,
    ) -> String {
        format!("{}/{}", self.kept_dir(space, workflow), copy_name(version))
    }

    /// The tombstone of a workflow: the bytes of its record at its last removal.
    pub(crate) fn tombstone(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        format!("{}/removed.json", self.kept_dir(space, workflow))
    }

    /// The paused state of a workflow.
    pub(crate) fn paused_state(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        format!("{}/paused.json", self.kept_dir(space, workflow))
    }

    /// The last scheduled interval of a workflow.
    pub(crate) fn last_interval(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        format!("{}/last-interval.json", self.kept_dir(space, workflow))
    }

    /// The folder of the audit records of a workflow.
    pub(crate) fn audit_dir(&self, space: &SpaceName, workflow: &WorkflowName) -> String {
        format!("{}/{AUDIT}", self.kept_dir(space, workflow))
    }

    /// One audit record of a workflow.
    pub(crate) fn audit_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        number: u32,
    ) -> String {
        format!("{}/{}", self.audit_dir(space, workflow), audit_name(number))
    }
}

/// The name of the accepted copy of a version: `v<version>.yaml`.
pub(crate) fn copy_name(version: u32) -> String {
    format!("v{version}.yaml")
}

/// The version that a copy name names, or `None` for any other name: `v`, a number from 1 to
/// 4294967295 in decimal digits without a leading zero, and `.yaml`.
pub(crate) fn version_of_copy_name(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('v')?.strip_suffix(".yaml")?;
    if digits.starts_with('0') || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // A text without digits and a number that is too great do not parse; 0 starts with a zero.
    digits.parse::<u32>().ok()
}

/// The name of an audit record: its number in ten digits, and `.json`.
pub(crate) fn audit_name(number: u32) -> String {
    format!("{number:010}.json")
}

/// The number that a record name names, or `None` for any other name: exactly ten decimal
/// digits that are a number from 1 to 4294967295, and `.json`.
pub(crate) fn number_of_audit_name(name: &str) -> Option<u32> {
    let digits = name.strip_suffix(".json")?;
    if digits.len() != 10 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok().filter(|number| *number != 0)
}

/// The workflow that the name of a folder below `workflows/<space>` is the name of, or `None`
/// for any other name.
pub(crate) fn workflow_of_folder_name(name: &str) -> Option<WorkflowName> {
    WorkflowName::new(name).ok()
}

/// The name of the marker of a run: `<space>.<workflow>.<run id>.json`. The three texts hold
/// no dot, so the name is the address of the run and splits in one way.
pub(crate) fn marker_name(run: &RunRef) -> String {
    format!(
        "{}.{}.{}{MARKER_SUFFIX}",
        run.space, run.workflow, run.run_id
    )
}

/// The run that a marker name is the address of, or `None` for any other name.
pub(crate) fn run_of_marker_name(name: &str) -> Option<RunRef> {
    let address = name.strip_suffix(MARKER_SUFFIX)?;
    let mut parts = address.split('.');
    let space = parts.next()?;
    let workflow = parts.next()?;
    let run_id = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    Some(RunRef {
        space: SpaceName::new(space).ok()?,
        workflow: WorkflowName::new(workflow).ok()?,
        run_id: run_id.parse::<RunId>().ok()?,
    })
}

/// The run id that the name of a run folder is the text of, or `None` for any other name.
pub(crate) fn run_of_folder_name(name: &str) -> Option<RunId> {
    name.parse::<RunId>().ok()
}

/// The parked name of a run: a dot, the run id and `.removed`. Every reader passes a name
/// that starts with a dot over.
pub(crate) fn parked_name(run_id: &RunId) -> String {
    format!(".{run_id}{PARKED_SUFFIX}")
}

/// The run id that a parked name holds, or `None` for any other name.
pub(crate) fn run_of_parked_name(name: &str) -> Option<RunId> {
    name.strip_prefix('.')?
        .strip_suffix(PARKED_SUFFIX)?
        .parse::<RunId>()
        .ok()
}

/// Whether a name is a log name: `attempt-`, a number from 1 to 4294967295 in decimal
/// digits without a leading zero, and `.log`.
pub(crate) fn is_log_name(name: &str) -> bool {
    let Some(digits) = name
        .strip_prefix(LOG_PREFIX)
        .and_then(|rest| rest.strip_suffix(LOG_SUFFIX))
    else {
        return false;
    };
    // A text without digits and a number that is too great do not parse; 0 starts with a
    // zero.
    !digits.starts_with('0')
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && digits.parse::<u32>().is_ok()
}

/// Whether a name is a temporary log name: a dot, a log name and `.tmp`.
pub(crate) fn is_temporary_log_name(name: &str) -> bool {
    name.strip_prefix('.')
        .and_then(|rest| rest.strip_suffix(TEMPORARY_SUFFIX))
        .is_some_and(is_log_name)
}

/// The run that a temporary marker name is of, or `None` for any other name: a dot, a
/// marker name and `.tmp`.
pub(crate) fn run_of_temporary_marker_name(name: &str) -> Option<RunRef> {
    run_of_marker_name(name.strip_prefix('.')?.strip_suffix(TEMPORARY_SUFFIX)?)
}

/// The space that the name of a folder below `runs` is the name of, or `None` for any other
/// name.
pub(crate) fn space_of_folder_name(name: &str) -> Option<SpaceName> {
    SpaceName::new(name).ok()
}

/// The path of the entry `name` of the folder `dir`. It is a text for a report: the name is
/// whatever a listing of the folder gave, and nothing is opened through it.
pub(crate) fn entry_of(dir: &str, name: &str) -> String {
    format!("{dir}/{name}")
}

/// The path of the entry `name` of the folder `dir`, for the cleanup, which looks at the
/// entry and removes it. The name is one that a listing of the folder gave and that one of
/// the functions of this module took as a name of the layout: a step key, a parked name, a
/// log name, a temporary log name or a temporary marker name. None of them holds a slash.
pub(crate) fn listed_entry(dir: &str, name: &str) -> String {
    format!("{dir}/{name}")
}

/// Whether a listing passes the entry over because of its name: it starts with a dot.
pub(crate) fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// The step key that the name of a step folder is the text of, or `None` for any other name.
pub(crate) fn step_of_folder_name(name: &str) -> Option<StepKey> {
    name.parse::<StepKey>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const R1_ID: &str = "2026-12-10T03-00-02Z_k7f2";

    fn run(space: &str, workflow: &str, id: &str) -> RunRef {
        RunRef {
            space: space.parse().unwrap(),
            workflow: workflow.parse().unwrap(),
            run_id: id.parse().unwrap(),
        }
    }

    /// Case 86.
    #[test]
    fn case_86_a_marker_name_is_at_most_160_bytes_and_reads_back_as_its_run_alone() {
        let long = "a".repeat(64);
        let longest = run(&long, &long, R1_ID);
        let name = marker_name(&longest);
        assert_eq!(name.len(), 160);
        assert_eq!(run_of_marker_name(&name), Some(longest));

        assert_eq!(
            run_of_marker_name("team.portal-export.2026-12-10T03-00-02Z_k7f2.json"),
            Some(run("team", "portal-export", R1_ID))
        );

        // The names of case 71: none is the marker of a run.
        for foreign in [
            ".team.x.2026-12-10T03-00-02Z_k7f2.json.tmp",
            "notes.txt",
            "team.portal-export.json",
            "Team.x.2026-12-10T03-00-02Z_k7f2.json",
            "team.x.2026-13-10T03-00-02Z_k7f2.json",
            "team.x.2026-12-10T03-00-02Z_k7f2.json.bak",
            "team.x.y.2026-12-10T03-00-02Z_k7f2.json",
        ] {
            assert_eq!(run_of_marker_name(foreign), None, "{foreign}");
        }
        // The folder and the link of case 71 have the name of a marker; they are left out
        // by their kind, not by their name.
        assert!(run_of_marker_name("team.y.2026-12-10T03-00-02Z_k7f2.json").is_some());
        assert!(run_of_marker_name("team.z.2026-12-10T03-00-02Z_k7f2.json").is_some());
    }

    #[test]
    fn the_root_loses_its_last_slashes_and_every_path_has_one_slash_after_it() {
        let r1 = run("team", "portal-export", R1_ID);
        let layout = Layout::new("/srv/pero/data//");
        assert_eq!(layout.root(), "/srv/pero/data");
        assert_eq!(layout.active_dir(), "/srv/pero/data/active");
        assert_eq!(
            layout.marker(&r1),
            "/srv/pero/data/active/team.portal-export.2026-12-10T03-00-02Z_k7f2.json"
        );
        let top = Layout::new("///");
        assert_eq!(top.root(), "/");
        assert_eq!(top.active_dir(), "/active");
        assert_eq!(
            top.run_state(&r1),
            "/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2/run.json"
        );
    }

    #[test]
    fn the_folders_of_the_runs_and_the_names_in_them() {
        let r1 = run("team", "portal-export", R1_ID);
        for (root, start) in [("/d", "/d/"), ("/d//", "/d/"), ("/", "/")] {
            let layout = Layout::new(root);
            assert_eq!(layout.runs_dir(), format!("{start}runs"));
            assert_eq!(
                layout.runs_space_dir(&r1.space),
                format!("{start}runs/team")
            );
            assert_eq!(
                layout.runs_workflow_dir(&r1.space, &r1.workflow),
                layout.workflow_dir(&r1)
            );
        }
        assert_eq!(run_of_folder_name(R1_ID), Some(r1.run_id));
        for foreign in ["2026-13-40T25-61-61Z_k7f2", "not-a-run-id", ".hidden", ""] {
            assert_eq!(run_of_folder_name(foreign), None, "{foreign:?}");
        }
        assert_eq!(
            entry_of("/d/runs/team", "notes.txt"),
            "/d/runs/team/notes.txt"
        );
        assert!(is_hidden(".DS_Store"));
        assert!(!is_hidden("a.b"));
    }

    #[test]
    fn the_places_of_a_step_are_below_its_folder() {
        let r1 = run("team", "portal-export", R1_ID);
        let hook: StepKey = "on_failure.0".parse().unwrap();
        let layout = Layout::new("/d");
        let dir = "/d/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2";
        assert_eq!(layout.workflow_dir(&r1), "/d/runs/team/portal-export");
        assert_eq!(layout.run_dir(&r1), dir);
        assert_eq!(layout.workflow_copy(&r1), format!("{dir}/workflow.yaml"));
        assert_eq!(layout.context_file(&r1), format!("{dir}/context.json"));
        assert_eq!(layout.steps_dir(&r1), format!("{dir}/steps"));
        assert_eq!(
            layout.step_state(&r1, &hook),
            format!("{dir}/steps/on_failure.0/state.json")
        );
        assert_eq!(
            layout.output_dir(&r1, &hook),
            format!("{dir}/steps/on_failure.0/output")
        );
        assert_eq!(
            layout.result_file(&r1, &hook, 2),
            format!("{dir}/steps/on_failure.0/attempt-2.result.json")
        );
        assert_eq!(
            layout.log_file(&r1, &hook, 2),
            format!("{dir}/steps/on_failure.0/attempt-2.log")
        );
        assert_eq!(step_of_folder_name("on_failure.0"), Some(hook));
        assert_eq!(step_of_folder_name(".hidden"), None);
        assert_eq!(step_of_folder_name("Not A Key"), None);
    }

    /// Case 47 of 117-state-probe-files: the paths of a place, and its names.
    #[test]
    fn case_47_the_paths_of_a_place_and_the_names_in_commands() {
        let c0: RunId = "2026-12-10T03-00-00Z_0000".parse().unwrap();
        for (root, start) in [("/data", "/data/"), ("/data//", "/data/"), ("/", "/")] {
            let layout = Layout::new(root);
            let dir = format!("{start}commands/2026-12-10T03-00-00Z_0000");
            assert_eq!(layout.commands_dir(), format!("{start}commands"));
            assert_eq!(layout.command_dir(&c0), dir);
            assert_eq!(layout.command_result(&c0), format!("{dir}/result.json"));
            assert_eq!(layout.command_log(&c0), format!("{dir}/output.log"));
            assert_eq!(
                layout.command_parked(&c0),
                format!("{start}commands/.2026-12-10T03-00-00Z_0000.removed")
            );
        }

        // A place name, a parked name, and three that are neither.
        let place = "2026-12-10T03-00-00Z_0000";
        let parked = ".2026-12-10T03-00-00Z_0000.removed";
        assert_eq!(run_of_folder_name(place), Some(c0.clone()));
        assert_eq!(run_of_parked_name(place), None);
        assert_eq!(run_of_parked_name(parked), Some(c0.clone()));
        assert_eq!(run_of_folder_name(parked), None);
        assert_eq!(parked_name(&c0), parked);
        for foreign in [".hidden", "notes.txt", "2026-13-40T25-61-61Z_k7f2"] {
            assert_eq!(run_of_folder_name(foreign), None, "{foreign}");
            assert_eq!(run_of_parked_name(foreign), None, "{foreign}");
        }
        assert_eq!(
            run_of_parked_name(".2026-13-40T25-61-61Z_k7f2.removed"),
            None
        );
    }

    /// Case 35 of 111-state-workflows: the names of LY2 and LY3.
    #[test]
    fn case_35_a_copy_name_and_a_record_name_have_one_spelling_and_read_back_as_their_number() {
        assert_eq!(copy_name(1), "v1.yaml");
        assert_eq!(copy_name(12), "v12.yaml");
        assert_eq!(copy_name(u32::MAX), "v4294967295.yaml");
        assert_eq!(audit_name(1), "0000000001.json");
        assert_eq!(audit_name(41), "0000000041.json");
        assert_eq!(audit_name(u32::MAX), "4294967295.json");
        for number in [1, 2, 9, 10, 12, 4_294_967_294, u32::MAX] {
            assert_eq!(version_of_copy_name(&copy_name(number)), Some(number));
            assert_eq!(number_of_audit_name(&audit_name(number)), Some(number));
        }

        // What LY2 calls no copy name, and a few more.
        for foreign in [
            "v0.yaml",
            "v01.yaml",
            "v4294967296.yaml",
            "V1.yaml",
            "v1.yml",
            "v.yaml",
            "v+1.yaml",
            "v-1.yaml",
            "v1.yaml.bak",
            ".v1.yaml.tmp",
            "v 1.yaml",
            "v1 .yaml",
            "v1/.yaml",
            "v../1.yaml",
            "1.yaml",
            "v\u{661}.yaml",
            "accepted.json",
            "",
        ] {
            assert_eq!(version_of_copy_name(foreign), None, "{foreign:?}");
        }

        // What LY3 calls no record name, and a few more.
        for foreign in [
            "0000000000.json",
            "1.json",
            "00000000001.json",
            "4294967296.json",
            "9999999999.json",
            "0000000001.json.bak",
            ".0000000002.json.tmp",
            "0000000079.JSON",
            "+000000001.json",
            "-000000001.json",
            "000000001 .json",
            "00000/0001.json",
            "\u{661}000000001.json",
            ".json",
            "",
        ] {
            assert_eq!(number_of_audit_name(foreign), None, "{foreign:?}");
        }

        assert_eq!(
            workflow_of_folder_name("portal-export"),
            Some("portal-export".parse().unwrap())
        );
        for foreign in ["Bad.Name", ".billing.tmp", "..", ".", "a/b", ""] {
            assert_eq!(workflow_of_folder_name(foreign), None, "{foreign:?}");
        }
    }

    /// Case 35 of 111-state-workflows: the paths of section 6.
    #[test]
    fn case_35_every_path_of_a_workflow_is_the_root_one_slash_and_its_row() {
        let space: SpaceName = "team".parse().unwrap();
        let workflow: WorkflowName = "portal-export".parse().unwrap();
        for (root, start) in [
            ("/srv/pero/data", "/srv/pero/data/"),
            ("/srv/pero/data//", "/srv/pero/data/"),
            ("/", "/"),
        ] {
            let layout = Layout::new(root);
            let dir = format!("{start}workflows/team/portal-export");
            assert_eq!(
                layout.kept_space_dir(&space),
                format!("{start}workflows/team")
            );
            assert_eq!(layout.kept_dir(&space, &workflow), dir);
            assert_eq!(
                layout.accepted_record(&space, &workflow),
                format!("{dir}/accepted.json")
            );
            assert_eq!(
                layout.accepted_copy(&space, &workflow, 12),
                format!("{dir}/v12.yaml")
            );
            assert_eq!(
                layout.tombstone(&space, &workflow),
                format!("{dir}/removed.json")
            );
            assert_eq!(
                layout.paused_state(&space, &workflow),
                format!("{dir}/paused.json")
            );
            assert_eq!(
                layout.last_interval(&space, &workflow),
                format!("{dir}/last-interval.json")
            );
            assert_eq!(layout.audit_dir(&space, &workflow), format!("{dir}/audit"));
            assert_eq!(
                layout.audit_record(&space, &workflow, 41),
                format!("{dir}/audit/0000000041.json")
            );
        }
    }
}

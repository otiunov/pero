//! Every path below the data root, and the name of a marker. No other module builds a path.

use pero_contracts::api::RunRef;
use pero_contracts::state::StepKey;
use pero_contracts::{RunId, SpaceName, WorkflowName};

/// The folder of the markers, directly below the data root.
const ACTIVE: &str = "active";
/// The folder of the runs, directly below the data root.
const RUNS: &str = "runs";
/// What ends the name of a marker.
const MARKER_SUFFIX: &str = ".json";

/// The places below one data root.
#[derive(Debug)]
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
}

//! Validation of a workflow that was read: every fault, in a fixed order.
//!
//! The faults about no single command come first: the variables, the parameters, the schedule,
//! the default timeout, the number of steps, the shared ids, the cycles and the lists that are too long.
//! The faults of the commands follow, command by command. No function here calls itself: the
//! cycle search is a loop over lists of positions, so the depth of the dependency graph costs
//! no stack.

use std::collections::HashMap;
use std::hash::Hash;

use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{
    Hook, ParamDef, ParamName, ParamType, ParamValue, ParamValueError, Schedule, SecretName, Step,
    Workflow,
};
use pero_contracts::{Duration, StepId};

use crate::cron::CronExpr;
use crate::fault::{TextField, ValidationError};
use crate::zone::Zone;

/// The most steps a workflow may have.
pub const MAX_STEPS: usize = 1_000;
/// The most commands that each of `on_success`, `on_failure`, `always`, `notify.failed` and
/// `notify.recovered` may have.
pub const MAX_LIST_COMMANDS: usize = 100;
/// The most faults that `validate` lists before it cuts the list.
pub const MAX_FAULTS: usize = 100;

/// The faults of a workflow, in their fixed order. Empty when it has none.
///
/// More than [`MAX_FAULTS`] faults are cut: the result then holds the first of them and one
/// [`ValidationError::TooManyFaults`], which stands after the last fault about no single
/// command.
pub fn validate(workflow: &Workflow) -> Vec<ValidationError> {
    let mut general = Faults::new();
    let mut commands = Faults::new();

    judge_vars(workflow, &mut general);
    for (param, def) in &workflow.params {
        judge_param(param, def, &mut general);
    }
    if let Some(schedule) = &workflow.schedule {
        judge_schedule(schedule, &mut general);
    }
    let shared = workflow
        .defaults
        .as_ref()
        .and_then(|defaults| defaults.timeout);
    if shared.is_some_and(Duration::is_zero) {
        general.push(ValidationError::ZeroDefaultTimeout);
    }
    judge_steps(&workflow.steps, shared, &mut general, &mut commands);

    let notify = workflow.notify.as_ref();
    let lists: [(CommandList, &[Hook]); 5] = [
        (CommandList::OnSuccess, &workflow.on_success),
        (CommandList::OnFailure, &workflow.on_failure),
        (CommandList::Always, &workflow.always),
        (
            CommandList::NotifyFailed,
            notify.map_or(&[], |notify| &notify.failed),
        ),
        (
            CommandList::NotifyRecovered,
            notify.map_or(&[], |notify| &notify.recovered),
        ),
    ];
    for (list, hooks) in lists {
        if hooks.len() > MAX_LIST_COMMANDS {
            general.push(ValidationError::TooManyCommands {
                list,
                count: hooks.len(),
            });
            continue;
        }
        for (position, hook) in hooks.iter().enumerate() {
            if commands.is_full() {
                break;
            }
            // A list that is judged has at most `MAX_LIST_COMMANDS` entries.
            let index = u32::try_from(position).unwrap_or(u32::MAX);
            let key = StepKey::Entry { list, index };
            judge_command(
                &key,
                hook.workdir.as_deref(),
                &hook.run,
                hook.timeout,
                shared,
                &hook.secrets,
                &mut commands,
            );
        }
    }

    cut(general.list, commands.list)
}

/// The two groups of faults as one list, cut when they hold more than `MAX_FAULTS` together.
fn cut(mut general: Vec<ValidationError>, commands: Vec<ValidationError>) -> Vec<ValidationError> {
    if general.len() + commands.len() <= MAX_FAULTS {
        general.extend(commands);
        return general;
    }
    let kept = general.len().min(MAX_FAULTS);
    general.truncate(kept);
    general.push(ValidationError::TooManyFaults);
    general.extend(commands.into_iter().take(MAX_FAULTS - kept));
    general
}

/// One of the two groups of faults. It keeps one fault more than `MAX_FAULTS`, which is all
/// that the cut needs: the first `MAX_FAULTS` faults and whether there are more.
struct Faults {
    list: Vec<ValidationError>,
}

impl Faults {
    fn new() -> Faults {
        Faults { list: Vec::new() }
    }

    fn push(&mut self, fault: ValidationError) {
        if !self.is_full() {
            self.list.push(fault);
        }
    }

    /// No further fault of this group changes the result.
    fn is_full(&self) -> bool {
        self.list.len() > MAX_FAULTS
    }
}

/// Which entry of its list a name or a text is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// No entry before it is equal to it.
    First,
    /// Exactly one entry before it is equal to it.
    Second,
    /// More than one entry before it is equal to it.
    Later,
}

/// The entries of one list that were seen so far.
struct Seen<'a, T: ?Sized> {
    /// For every entry seen, whether it was seen more than once.
    again: HashMap<&'a T, bool>,
}

impl<'a, T: Hash + Eq + ?Sized> Seen<'a, T> {
    fn new() -> Seen<'a, T> {
        Seen {
            again: HashMap::new(),
        }
    }

    fn entry(&mut self, item: &'a T) -> Entry {
        match self.again.get_mut(item) {
            None => {
                self.again.insert(item, false);
                Entry::First
            }
            Some(again) if !*again => {
                *again = true;
                Entry::Second
            }
            Some(_) => Entry::Later,
        }
    }
}

fn judge_vars(workflow: &Workflow, out: &mut Faults) {
    let mut seen = Seen::new();
    for name in &workflow.vars {
        if seen.entry(name) == Entry::Second {
            out.push(ValidationError::DuplicateVar { name: name.clone() });
        }
    }
}

/// The faults of `schedule`: its expression, whether the schedule is on or not, and its zone
/// when it names one. The zone of a workflow that names none is the zone of its space, which
/// is not known here. The time zone database of the system is read only for a zone that is
/// written and is not `UTC`.
fn judge_schedule(schedule: &Schedule, out: &mut Faults) {
    if let Err(error) = CronExpr::parse(&schedule.cron) {
        out.push(ValidationError::InvalidCron { error });
    }
    if let Some(zone) = &schedule.timezone
        && let Err(error) = Zone::named(zone)
    {
        out.push(ValidationError::InvalidTimeZone { error });
    }
}

fn judge_param(param: &ParamName, def: &ParamDef, out: &mut Faults) {
    if def.kind == ParamType::Choice {
        if def.choices.is_empty() {
            out.push(ValidationError::NoChoices {
                param: param.clone(),
            });
        }
        let mut seen = Seen::new();
        for choice in &def.choices {
            match seen.entry(choice.as_str()) {
                Entry::First if choice.contains('\0') => out.push(ValidationError::NulInChoice {
                    param: param.clone(),
                    choice: choice.clone(),
                }),
                Entry::Second => out.push(ValidationError::DuplicateChoice {
                    param: param.clone(),
                    choice: choice.clone(),
                }),
                Entry::First | Entry::Later => {}
            }
        }
    } else if !def.choices.is_empty() {
        out.push(ValidationError::ChoicesNotAllowed {
            param: param.clone(),
            kind: def.kind,
        });
    }

    if let ParamValue::String(default) = &def.default
        && default.contains('\0')
    {
        out.push(ValidationError::NulInDefault {
            param: param.clone(),
            default: default.clone(),
        });
    }
    match def.check_value(&def.default) {
        Ok(()) => {}
        Err(ParamValueError::WrongType { .. }) => out.push(ValidationError::DefaultWrongType {
            param: param.clone(),
            expected: def.kind,
            default: def.default.clone(),
        }),
        Err(ParamValueError::NotAChoice { value, .. }) => {
            // Without choices the fault is that there are none, which is already said.
            if !def.choices.is_empty() {
                out.push(ValidationError::DefaultNotAChoice {
                    param: param.clone(),
                    default: value,
                });
            }
        }
    }
}

/// The number of the steps, the shared ids and the cycles, into `general`, and the faults of
/// every step, into `commands`.
fn judge_steps(
    steps: &[Step],
    shared: Option<Duration>,
    general: &mut Faults,
    commands: &mut Faults,
) {
    if steps.is_empty() {
        general.push(ValidationError::NoSteps);
        return;
    }
    if steps.len() > MAX_STEPS {
        // Above the limit no step is looked at.
        general.push(ValidationError::TooManySteps { count: steps.len() });
        return;
    }

    // An id names the first step that has it.
    let mut named: HashMap<&StepId, usize> = HashMap::with_capacity(steps.len());
    let mut sharing = vec![0usize; steps.len()];
    for (position, step) in steps.iter().enumerate() {
        let first = *named.entry(&step.id).or_insert(position);
        sharing[first] += 1;
    }
    for (step, &count) in steps.iter().zip(&sharing) {
        if count > 1 {
            general.push(ValidationError::DuplicateStepId {
                id: step.id.clone(),
                count,
            });
        }
    }

    let mut edges: Vec<Vec<usize>> = Vec::with_capacity(steps.len());
    for step in steps {
        let mut targets = Vec::new();
        each_need(step, &named, |_, need| {
            if let Need::Step(target) = need {
                targets.push(target);
            }
        });
        edges.push(targets);
    }
    find_cycles(steps, &edges, general);

    for step in steps {
        if commands.is_full() {
            break;
        }
        judge_step(step, &named, shared, commands);
    }
}

/// What one entry of `needs` is.
enum Need {
    /// A first entry that is the id of the step itself.
    Own,
    /// A first entry that names no step.
    Unknown,
    /// A first entry that names the step at this position: an edge of the graph.
    Step(usize),
    /// A second entry, whatever it names.
    Repeated,
}

/// Calls `each` for the entries of `needs` of a step, in the order written, with what each
/// is. An entry that is neither a first nor a second entry is passed over.
fn each_need<'a>(
    step: &'a Step,
    named: &HashMap<&StepId, usize>,
    mut each: impl FnMut(&'a StepId, Need),
) {
    let mut seen = Seen::new();
    for need in &step.needs {
        match seen.entry(need) {
            Entry::Later => {}
            Entry::Second => each(need, Need::Repeated),
            Entry::First if *need == step.id => each(need, Need::Own),
            Entry::First => match named.get(need) {
                Some(&target) => each(need, Need::Step(target)),
                None => each(need, Need::Unknown),
            },
        }
    }
}

/// The cycle search. `edges` holds, for every step, the positions of the steps it needs, in
/// the order of its entries, without the step itself and without a position twice.
///
/// Steps are free or not. The release sets free every step whose every edge leads to a free
/// step. Then a walk starts at the first step that is not free and follows, from every step,
/// its first edge to a step that is not free, until it meets a step for the second time: the
/// steps from there on are a cycle. They are set free, and the search goes on.
fn find_cycles(steps: &[Step], edges: &[Vec<usize>], out: &mut Faults) {
    let count = steps.len();
    // For every step, the steps that have an edge to it.
    let mut needed_by: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (position, targets) in edges.iter().enumerate() {
        for &target in targets {
            needed_by[target].push(position);
        }
    }
    // For every step that is not free, the number of its edges to steps that are not free.
    let mut open: Vec<usize> = edges.iter().map(Vec::len).collect();
    let mut free = vec![false; count];
    let mut freed: Vec<usize> = Vec::new();
    for position in 0..count {
        if open[position] == 0 {
            free[position] = true;
            freed.push(position);
        }
    }
    release(&mut freed, &needed_by, &mut open, &mut free);

    // Free steps stay free, so the first step that is not free and the first edge of a step
    // to a step that is not free only ever move forward.
    let mut start = 0;
    let mut next_edge = vec![0usize; count];
    // The place of a step in the current walk.
    let mut place: Vec<Option<usize>> = vec![None; count];
    let mut walk: Vec<usize> = Vec::new();
    loop {
        while start < count && free[start] {
            start += 1;
        }
        if start == count || out.is_full() {
            return;
        }

        walk.clear();
        let mut current = start;
        let met = loop {
            if let Some(met) = place[current] {
                break Some(met);
            }
            place[current] = Some(walk.len());
            walk.push(current);
            let targets = &edges[current];
            while targets
                .get(next_edge[current])
                .is_some_and(|&target| free[target])
            {
                next_edge[current] += 1;
            }
            match targets.get(next_edge[current]) {
                Some(&target) => current = target,
                None => break None,
            }
        };
        for &position in &walk {
            place[position] = None;
        }
        // After the release every step that is not free has an edge to a step that is not
        // free, so the walk always meets a step again.
        let Some(met) = met else {
            return;
        };

        let cycle = &walk[met..];
        // The cycle starts with its step that stands first in the file.
        let turn = cycle
            .iter()
            .enumerate()
            .min_by_key(|&(_, &position)| position)
            .map_or(0, |(turn, _)| turn);
        let ids = cycle[turn..]
            .iter()
            .chain(&cycle[..turn])
            .map(|&position| steps[position].id.clone())
            .collect();
        out.push(ValidationError::Cycle { steps: ids });

        for &position in cycle {
            free[position] = true;
            freed.push(position);
        }
        release(&mut freed, &needed_by, &mut open, &mut free);
    }
}

/// Sets free every step whose every edge leads to a free step, starting from the steps in
/// `freed`, which were just set free. Leaves `freed` empty.
fn release(
    freed: &mut Vec<usize>,
    needed_by: &[Vec<usize>],
    open: &mut [usize],
    free: &mut [bool],
) {
    while let Some(position) = freed.pop() {
        for &dependent in &needed_by[position] {
            if free[dependent] {
                continue;
            }
            open[dependent] = open[dependent].saturating_sub(1);
            if open[dependent] == 0 {
                free[dependent] = true;
                freed.push(dependent);
            }
        }
    }
}

/// The faults of one step, in the order of its fields.
fn judge_step(
    step: &Step,
    named: &HashMap<&StepId, usize>,
    shared: Option<Duration>,
    out: &mut Faults,
) {
    each_need(step, named, |need, kind| match kind {
        Need::Step(_) => {}
        Need::Own => out.push(ValidationError::SelfNeed {
            step: step.id.clone(),
        }),
        Need::Unknown => out.push(ValidationError::UnknownNeed {
            step: step.id.clone(),
            need: need.clone(),
        }),
        Need::Repeated => out.push(ValidationError::DuplicateNeed {
            step: step.id.clone(),
            need: need.clone(),
        }),
    });

    let key = StepKey::Step(step.id.clone());
    judge_command(
        &key,
        step.workdir.as_deref(),
        &step.run,
        step.timeout,
        shared,
        &step.secrets,
        out,
    );

    if let Some(probe) = &step.probe {
        if is_blank(probe) {
            out.push(ValidationError::BlankProbe {
                step: step.id.clone(),
            });
        }
        judge_nul(&key, TextField::Probe, probe, out);
    }
    if let Some(check) = &step.check {
        judge_nul(&key, TextField::CheckFile, &check.file, out);
        judge_nul(&key, TextField::CheckSchema, &check.schema, out);
    }
}

/// The faults of what a step and an entry of a list share, in the order `workdir`, `run`,
/// the timeout, `secrets`.
fn judge_command(
    key: &StepKey,
    workdir: Option<&str>,
    run: &str,
    own: Option<Duration>,
    shared: Option<Duration>,
    secrets: &[SecretName],
    out: &mut Faults,
) {
    if let Some(workdir) = workdir {
        judge_nul(key, TextField::Workdir, workdir, out);
    }

    if is_blank(run) {
        out.push(ValidationError::BlankRun { step: key.clone() });
    }
    judge_nul(key, TextField::Run, run, out);

    match own {
        None if shared.is_none() => out.push(ValidationError::MissingTimeout { step: key.clone() }),
        Some(own) if own.is_zero() => out.push(ValidationError::ZeroTimeout { step: key.clone() }),
        // A zero default is one fault of the workflow and none of the command that uses it.
        None | Some(_) => {}
    }

    let mut seen = Seen::new();
    for name in secrets {
        if seen.entry(name) == Entry::Second {
            out.push(ValidationError::DuplicateSecret {
                step: key.clone(),
                name: name.clone(),
            });
        }
    }
}

fn judge_nul(key: &StepKey, field: TextField, text: &str, out: &mut Faults) {
    if text.contains('\0') {
        out.push(ValidationError::NulCharacter {
            step: key.clone(),
            field,
        });
    }
}

/// Every character is white space; the empty text is blank, and a NUL is not white space.
fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use pero_contracts::workflow::{Notify, WORKFLOW_FORMAT};

    use super::*;
    use crate::cron::CronError;
    use crate::parse;
    use crate::zone::ZoneError;

    /// `F(top, extra)` of the specification, section 6.1.
    fn f(top: &str, extra: &str) -> String {
        format!(
            "format: 1\nname: w\n{top}steps:\n  - id: a\n    run: echo\n    timeout: 1m\n{extra}"
        )
    }

    /// `G(items)` of the specification: `id` or `id: n1 n2`.
    fn g(items: &[&str]) -> String {
        let mut file = String::from("format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n");
        for item in items {
            match item.split_once(": ") {
                None => file.push_str(&format!("  - {{id: {item}, run: echo}}\n")),
                Some((id, needs)) => file.push_str(&format!(
                    "  - {{id: {id}, run: echo, needs: [{}]}}\n",
                    needs.split(' ').collect::<Vec<_>>().join(", ")
                )),
            }
        }
        file
    }

    fn texts(file: &str) -> Vec<String> {
        let workflow = match parse(file) {
            Ok(workflow) => workflow,
            Err(error) => panic!("the file does not read: {error}\n{file}"),
        };
        validate(&workflow)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    fn id(text: &str) -> StepId {
        StepId::new(text).unwrap()
    }

    /// A step built by hand, with a timeout.
    fn step(name: &str, needs: Vec<StepId>) -> Step {
        Step {
            id: id(name),
            needs,
            workdir: None,
            run: "echo".to_owned(),
            timeout: Some(Duration::from_secs(60)),
            retries: None,
            grace: None,
            secrets: Vec::new(),
            pool: None,
            probe: None,
            check: None,
            safe_to_restart: None,
        }
    }

    fn hook(run: &str) -> Hook {
        Hook {
            workdir: None,
            run: run.to_owned(),
            timeout: None,
            secrets: Vec::new(),
        }
    }

    /// A workflow built by hand around its steps.
    fn workflow(steps: Vec<Step>) -> Workflow {
        Workflow {
            format: WORKFLOW_FORMAT,
            name: "w".parse().unwrap(),
            description: None,
            vars: Vec::new(),
            params: BTreeMap::new(),
            schedule: None,
            concurrency: None,
            defaults: None,
            steps,
            on_success: Vec::new(),
            on_failure: Vec::new(),
            always: Vec::new(),
            notify: None,
        }
    }

    /// `FULL` of the specification, section 6.1: the `EXAMPLE` of 011 without its `schedule`
    /// block.
    const FULL: &str = r#"format: 1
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

    fn cycle(count: usize, chain: &str) -> String {
        format!(
            "the steps need each other in a cycle of {count} steps: {chain} (each needs the next)"
        )
    }

    fn too_many_commands(list: &str) -> String {
        format!("{list} has 101 commands, and a list of commands has at most 100")
    }

    const TOO_MANY_FAULTS: &str =
        "more than 100 faults were found, and only the first 100 are listed";

    /// Case 10: a value that no file holds.
    #[test]
    fn a_million_steps_built_by_hand_give_one_fault() {
        let mut steps = Vec::with_capacity(1_000_000);
        steps.push(step("s0", Vec::new()));
        for index in 1..1_000_000 {
            steps.push(step(
                &format!("s{index}"),
                vec![id(&format!("s{}", index - 1))],
            ));
        }
        assert_eq!(
            validate(&workflow(steps)),
            vec![ValidationError::TooManySteps { count: 1_000_000 }]
        );
    }

    /// Case 55: 1,000 steps of which each needs every other.
    #[test]
    fn a_thousand_steps_that_all_need_each_other_are_cut_at_a_hundred_cycles() {
        let ids: Vec<StepId> = (0..1_000).map(|index| id(&format!("s{index}"))).collect();
        let steps = (0..1_000)
            .map(|index| {
                let needs = ids
                    .iter()
                    .enumerate()
                    .filter(|&(other, _)| other != index)
                    .map(|(_, id)| id.clone())
                    .collect();
                step(&format!("s{index}"), needs)
            })
            .collect();
        let faults = validate(&workflow(steps));
        assert_eq!(faults.len(), 101);
        assert_eq!(faults[0].to_string(), cycle(2, "s0 -> s1 -> s0"));
        for (index, fault) in faults.iter().take(100).enumerate() {
            assert_eq!(
                *fault,
                ValidationError::Cycle {
                    steps: vec![ids[2 * index].clone(), ids[2 * index + 1].clone()]
                }
            );
        }
        assert_eq!(faults[100], ValidationError::TooManyFaults);
    }

    /// Case 80. What the reader does with a null is an open decision (100, section 11): the
    /// case holds as long as a null reads as absent.
    #[test]
    fn a_null_timeout_is_no_timeout() {
        let file = "format: 1\nname: w\nsteps:\n  - {id: a, run: echo, timeout: ~}\n";
        let workflow = parse(file).unwrap();
        assert_eq!(workflow.steps[0].timeout, None);
        assert_eq!(
            validate(&workflow),
            vec![ValidationError::MissingTimeout {
                step: StepKey::Step(id("a"))
            }]
        );
    }

    /// Case 196 of 102, which replaces case 163 of 101: a `schedule` built by hand.
    #[test]
    fn a_schedule_built_by_hand_is_judged_without_a_panic() {
        // (a) A text that no file holds: longer than a file may be, and an empty zone.
        let mut built = workflow(vec![step("a", Vec::new())]);
        let cron = "x".repeat(300_000);
        built.schedule = Some(Schedule {
            cron: cron.clone(),
            timezone: Some(String::new()),
            enabled: None,
        });
        assert_eq!(
            validate(&built),
            vec![
                ValidationError::InvalidCron {
                    error: CronError::FieldCount { cron, found: 1 }
                },
                ValidationError::InvalidTimeZone {
                    error: ZoneError::Unknown {
                        zone: String::new()
                    }
                },
            ]
        );
        for fault in validate(&built) {
            assert_eq!(fault.step(), None);
            assert!(fault.to_string().chars().count() <= 348);
            assert!(std::error::Error::source(&fault).is_none());
        }

        // (b) No zone is written: none is looked up.
        built.schedule = Some(Schedule {
            cron: "0 3 * * *".to_owned(),
            timezone: None,
            enabled: None,
        });
        assert_eq!(validate(&built), Vec::new());

        // (c) No schedule.
        built.schedule = None;
        assert_eq!(validate(&built), Vec::new());
    }

    /// 102, V1 to V3: `FULL` has no schedule and no fault, and with the `schedule` block of
    /// the `EXAMPLE` of 011 put back it has none either.
    #[test]
    fn the_example_with_its_schedule_has_no_fault() {
        assert_eq!(texts(FULL), Vec::<String>::new());
        let block =
            "schedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\n  enabled: true\n\n";
        assert_eq!(FULL.matches("concurrency:\n").count(), 1);
        let example = FULL.replace("concurrency:\n", &format!("{block}concurrency:\n"));
        let read = parse(&example).unwrap();
        assert!(read.schedule.is_some());
        // The example names a zone, so this test needs the database of the system.
        if let Err(error) = Zone::named("Europe/Warsaw") {
            panic!(
                "{error}: the tests need the IANA time zone database of the system, 2022b or newer (the package tzdata on Linux)"
            );
        }
        assert_eq!(validate(&read), Vec::new());
    }

    /// 102, V2 to V6: both faults of a schedule are reported, the expression first, between
    /// the parameters and the default timeout, also when the schedule is off.
    #[test]
    fn the_faults_of_a_schedule_stand_between_the_parameters_and_the_default_timeout() {
        assert_eq!(
            texts(&f(
                "params:\n  p: {type: choice, default: x}\nschedule: {cron: not a cron, timezone: Nowhere/None}\ndefaults: {timeout: 0s}\n",
                ""
            )),
            vec![
                "the parameter p has the type choice and no choices",
                "schedule.cron is not valid: the cron expression \"not a cron\" must have 5 fields (minute, hour, day of month, month, day of week) and has 3",
                "schedule.timezone is not valid: the time zone \"Nowhere/None\" is not in the time zone database of the system",
                "defaults.timeout is 0s, and a timeout is at least 1s",
            ]
        );
    }

    /// Gap of the acceptance tests of 102, V6: `enabled` plays no part for the zone either.
    #[test]
    fn the_zone_of_a_schedule_that_is_off_is_judged() {
        let zone_fault = "schedule.timezone is not valid: the time zone \"Mars/Olympus\" is not in the time zone database of the system";
        let cron_fault = "schedule.cron is not valid: the cron expression \"61 * * * *\" has \"61\" in the minute field, which takes 0 to 59";
        for enabled in ["", ", enabled: true", ", enabled: false"] {
            assert_eq!(
                texts(&f(
                    &format!(
                        "schedule: {{cron: \"0 3 * * *\", timezone: Mars/Olympus{enabled}}}\n"
                    ),
                    ""
                )),
                vec![zone_fault],
                "{enabled:?}"
            );
            assert_eq!(
                texts(&f(
                    &format!(
                        "schedule: {{cron: \"61 * * * *\", timezone: Mars/Olympus{enabled}}}\n"
                    ),
                    ""
                )),
                vec![cron_fault, zone_fault],
                "{enabled:?}"
            );
            assert_eq!(
                texts(&f(
                    &format!("schedule: {{cron: \"0 3 * * *\", timezone: UTC{enabled}}}\n"),
                    ""
                )),
                Vec::<String>::new(),
                "{enabled:?}"
            );
        }
    }

    /// Case 197 of 102, the backlog of 101 (code review 1, finding 1): a list that is too
    /// long is still reported once the group of the commands is full.
    #[test]
    fn a_list_that_is_too_long_is_reported_when_the_commands_are_full() {
        let mut file = String::from("format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n");
        for index in 0..=100 {
            file.push_str(&format!("  - {{id: u{index}, run: echo, needs: [nope]}}\n"));
        }
        file.push_str("on_success:\n  - {run: x}\non_failure:\n");
        file.push_str(&"  - {run: x}\n".repeat(101));
        let mut expected = vec![too_many_commands("on_failure"), TOO_MANY_FAULTS.to_owned()];
        for index in 0..=98 {
            expected.push(format!(
                "u{index}: needs names nope, and the workflow has no step with that id"
            ));
        }
        assert_eq!(expected.len(), 101);
        assert_eq!(texts(&file), expected);
    }

    /// Gap 1 of the acceptance tests: the place of `TooManyCommands` in O1, after the
    /// parameters, the default timeout, the ids and the cycles, and the order of the five
    /// lists, which is not the order of the file.
    #[test]
    fn too_many_commands_stand_last_among_the_faults_about_no_command() {
        let hooks = "  - {run: x}\n".repeat(101);
        let notifications = "    - {run: x}\n".repeat(101);
        let file = format!(
            "format: 1\nname: w\nparams:\n  p: {{type: bool, default: x}}\ndefaults: {{timeout: 0s}}\nsteps:\n  - {{id: a, run: echo, needs: [b]}}\n  - {{id: b, run: echo, needs: [a]}}\n  - {{id: b, run: echo}}\nnotify:\n  recovered:\n{notifications}  failed:\n{notifications}always:\n{hooks}on_failure:\n{hooks}on_success:\n{hooks}"
        );
        assert_eq!(
            texts(&file),
            vec![
                "the default of the parameter p is the text \"x\", and its type is bool: a boolean is written true or false, without quotes".to_owned(),
                "defaults.timeout is 0s, and a timeout is at least 1s".to_owned(),
                "the step id b is used by 2 steps, and a step id is unique in a workflow".to_owned(),
                cycle(2, "a -> b -> a"),
                too_many_commands("on_success"),
                too_many_commands("on_failure"),
                too_many_commands("always"),
                too_many_commands("notify.failed"),
                too_many_commands("notify.recovered"),
            ]
        );
    }

    /// Gap 2 of the acceptance tests: V1, P3 and C5 report a repeated name in the order of
    /// the second entries, not of the first.
    #[test]
    fn repeats_are_reported_in_the_order_of_their_second_entries() {
        let file = f(
            "vars: [A, B, B, A]\nparams:\n  p: {type: choice, choices: [a, b, b, a], default: a}\n",
            "    secrets: [S, T, T, S]\n",
        );
        assert_eq!(
            texts(&file),
            vec![
                "vars names the variable B more than once",
                "vars names the variable A more than once",
                "the parameter p lists the choice \"b\" more than once",
                "the parameter p lists the choice \"a\" more than once",
                "a: secrets names the secret T more than once",
                "a: secrets names the secret S more than once",
            ]
        );
        // The same holds for `needs` (N4).
        assert_eq!(
            texts(&g(&["a", "b", "c: a b b a"])),
            vec![
                "c: needs names the step b more than once",
                "c: needs names the step a more than once",
            ]
        );
    }

    /// Gap 3 of the acceptance tests: Y2, step 5 sets free the steps of the cycle and not the
    /// whole walk, so the step the walk started from is still found in its own cycle.
    #[test]
    fn only_the_cycle_of_a_walk_is_set_free() {
        assert_eq!(
            texts(&g(&["t: a u", "a: b", "b: a", "u: t"])),
            vec![cycle(2, "a -> b -> a"), cycle(2, "t -> u -> t")]
        );
    }

    /// Design review 1, finding 2: the longest text that `validate` makes for a file has 349
    /// characters, a cycle of 1,000 steps with ids of 64 characters.
    #[test]
    fn the_longest_text_of_a_file_has_349_characters() {
        let name = |index: usize| format!("{index:s>64}");
        let items: Vec<String> = (0..1_000)
            .map(|index| format!("{}: {}", name(index), name((index + 1) % 1_000)))
            .collect();
        let items: Vec<&str> = items.iter().map(String::as_str).collect();
        let file = g(&items);
        assert!(file.len() <= crate::MAX_WORKFLOW_BYTES);
        let faults = validate(&parse(&file).unwrap());
        assert_eq!(faults.len(), 1);
        let text = faults[0].to_string();
        assert_eq!(text.chars().count(), 349);
        assert_eq!(
            text,
            cycle(
                1_000,
                &format!(
                    "{} -> {} -> {} -> ... -> {}",
                    name(0),
                    name(1),
                    name(2),
                    name(0)
                )
            )
        );
    }

    #[test]
    fn a_cycle_starts_with_its_first_step_in_the_file_and_follows_the_needs() {
        assert_eq!(
            validate(&parse(&g(&["x: c", "a: b", "b: c", "c: a"])).unwrap()),
            vec![ValidationError::Cycle {
                steps: vec![id("a"), id("b"), id("c")]
            }]
        );
        // A chain written backwards is released without a walk.
        assert_eq!(texts(&g(&["c: b", "b: a", "a"])), Vec::<String>::new());
        // A second loop through a freed step is not reported.
        assert_eq!(
            texts(&g(&["a: b", "b: a c", "c: b"])),
            vec![cycle(2, "a -> b -> a")]
        );
    }

    #[test]
    fn a_shared_id_names_its_first_step_and_every_step_is_judged() {
        // The second `a` needs `a`, which is its own id: no edge and a fault of its own.
        assert_eq!(
            texts(&g(&["a: b", "a: a", "b: a"])),
            vec![
                "the step id a is used by 2 steps, and a step id is unique in a workflow"
                    .to_owned(),
                cycle(2, "a -> b -> a"),
                "a: needs names the step itself".to_owned(),
            ]
        );
    }

    #[test]
    fn above_the_step_limit_the_lists_are_still_judged() {
        let steps = (0..=MAX_STEPS)
            .map(|index| step("same", vec![id(&format!("s{index}"))]))
            .collect();
        let mut built = workflow(steps);
        built.on_success = vec![hook(" ")];
        built.notify = Some(Notify {
            mode: None,
            failed: Vec::new(),
            recovered: vec![hook("x"); MAX_LIST_COMMANDS + 1],
        });
        let on_success = StepKey::Entry {
            list: CommandList::OnSuccess,
            index: 0,
        };
        assert_eq!(
            validate(&built),
            vec![
                ValidationError::TooManySteps { count: 1_001 },
                ValidationError::TooManyCommands {
                    list: CommandList::NotifyRecovered,
                    count: 101
                },
                ValidationError::BlankRun {
                    step: on_success.clone()
                },
                ValidationError::MissingTimeout { step: on_success },
            ]
        );
    }

    #[test]
    fn a_list_at_its_limit_is_judged_and_one_above_it_is_not() {
        let mut built = workflow(vec![step("a", Vec::new())]);
        built.always = vec![hook("x"); MAX_LIST_COMMANDS];
        built.on_failure = vec![hook(""); 1_000_000];
        let faults = validate(&built);
        assert_eq!(faults.len(), 101);
        assert_eq!(
            faults[0],
            ValidationError::TooManyCommands {
                list: CommandList::OnFailure,
                count: 1_000_000
            }
        );
        assert_eq!(faults[1], ValidationError::TooManyFaults);
        assert_eq!(
            faults[100],
            ValidationError::MissingTimeout {
                step: StepKey::Entry {
                    list: CommandList::Always,
                    index: 98
                }
            }
        );
    }

    #[test]
    fn the_cut_keeps_a_hundred_faults_and_says_so_after_the_general_ones() {
        let needs = |count: usize| {
            let names: Vec<String> = (0..count).map(|index| format!("x{index}")).collect();
            format!("    needs: [{}]\n", names.join(", "))
        };
        assert_eq!(texts(&f("vars: [A, A]\n", &needs(99))).len(), 100);
        let cut = texts(&f("vars: [A, A]\n", &needs(100)));
        assert_eq!(cut.len(), 101);
        assert_eq!(cut[0], "vars names the variable A more than once");
        assert_eq!(cut[1], TOO_MANY_FAULTS);
        assert_eq!(
            cut[100],
            "a: needs names x98, and the workflow has no step with that id"
        );
        let first = texts(&f("", &needs(500)));
        assert_eq!(first.len(), 101);
        assert_eq!(first[0], TOO_MANY_FAULTS);
    }

    #[test]
    fn a_text_with_a_nul_is_not_blank_and_other_white_space_is() {
        assert!(is_blank(""));
        assert!(is_blank(" \t\n\u{a0}\u{2028}"));
        assert!(!is_blank("\0"));
        assert!(!is_blank(" \0"));
        assert!(!is_blank("\u{200b}"));
        assert!(!is_blank("# nothing"));
    }

    #[test]
    fn the_same_workflow_gives_the_same_faults() {
        let items: Vec<String> = (0..40)
            .flat_map(|index| [format!("d{index}"), format!("d{index}: q{index} d{index}")])
            .collect();
        let items: Vec<&str> = items.iter().map(String::as_str).collect();
        let workflow = parse(&g(&items)).unwrap();
        let faults = validate(&workflow);
        assert_eq!(faults.len(), 101);
        for _ in 0..5 {
            assert_eq!(validate(&workflow), faults);
        }
    }
}

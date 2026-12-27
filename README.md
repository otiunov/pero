# Pero: lightweight orchestrator concept

Brainstorming notes, 25 December 2026.

## Goal

Pero (from the Ukrainian word for “feather”) is a lightweight workflow orchestrator, an alternative to Apache Airflow. The main idea: minimum components and minimum resources. Local state files replace the database, and workflows live next to the orchestrator.

Agents will be among the main users, so everything must suit them: files, declarative definitions, MCP.

Lightness budget, checked by tests: an idle daemon with 100 workflows uses at most 30 MB of memory and close to zero CPU, and starts in under one second.

## Architecture

- **Daemon in Rust.** One always-running process that keeps the schedule and starts workflows. Rust was chosen for fast, efficient file reading.
- **One API.** Everything else is a thin client of it.
- **MCP server built into the daemon.** It is the same API in another wrapper, with no separate service: over the network the daemon serves it itself, locally a short-lived bridge, pero mcp, does.
- **UI without a separate service.** Static pages embedded in the binary and served by the pero ui command when needed; they call the daemon’s API to show state.
- **Two kinds of runs:** scheduled and ad hoc, that is, started manually through the API.
- **History API:** which workflows ran, when, with what result, and the current state.

### Daemon supervision

Hooks and notifications are run by the daemon. If the daemon itself dies they do not fire, so outside supervision is needed.

- **Service.** The daemon is installed as a service: systemd on Linux, launchd on macOS. The system restarts it after a crash. The pero install command sets the service up.
- **Heartbeat.** Second wave, optional: once a minute the daemon calls an external address set in the configuration. An external service raises an alarm when the heartbeat does not arrive.

* **The daemon’s own log.** The daemon writes its log only to standard error. It keeps no log files of its own and rotates nothing.
* On Linux systemd collects it, and it is read with journalctl. On macOS the launchd setup written by pero install sends it to a file in the data root, and pero prune trims that file.
* The log level is a setting in the configuration file, with the usual environment override.

### Layout on disk and configuration

The daemon reads one configuration file in TOML. Its path comes from the --config option or the PERO\_CONFIG environment variable. The file names three roots, and the daemon writes only into the data root.

| Root | Holds | Who writes |
| --- | --- | --- |
| Spaces root | One subfolder per space: its sources with the workflow YAML files, and no settings | Git sync or manual edits, outside the daemon. The daemon only reads this root |
| Apps root | The applications that steps run, each in its own folder. They are deployed separately, for example from their own repositories | Deployment, outside Pero |
| Data root | Run folders, active run markers, last scheduled interval files, paused states, the archive, the accepted copy of every workflow with its version and hash, and the workflow files of API-managed spaces | The daemon |

- A space can override the apps root in its configuration.
- A step’s workdir is relative to the apps root, so workflow files stay the same on every machine.
- Secret files live outside the spaces root, because that root is usually a git repository.
- Three kinds of repositories: Pero itself; the orchestration repository with workflows only; application repositories with the task code.

* **Other settings in the same file:** the socket path, the global limit on concurrent steps, retention rules, the PATH for steps, and later the network port and TLS.
* **Order of precedence:** an environment variable overrides the file, and the file overrides the built-in default. Every setting has a default, so the file is optional.
* **Environment overrides** are named PERO\_DAEMON\_ plus the setting name, for example PERO\_DAEMON\_SPACES\_ROOT. The prefix differs from the PERO\_ variables passed to steps, so the two never mix. Steps do not inherit the daemon’s environment, so these values do not reach them.

- **A space can point to any folder.** Normally every space is a subfolder of the spaces root, and each subfolder can be its own clone on its own branch. As a fallback, the configuration can register a space by name with an explicit path.

* **Per-space settings live in the daemon configuration**, not in the repository, because the repository is the same on every branch: variables, pools, the time zone, default notifications, the management mode, the parent space, access, whether schedules are on by default, the apps root override and the secrets file. Each space has its own small file in a folder next to the main configuration file. The main file gives defaults for all spaces and a space file overrides them. The full order is: built-in default, main file, parent space, the space’s own file. Daemon-wide settings such as the socket path and the roots exist only in the main file; the parent and access exist only in the space file.

### Spaces and sources

A space and a repository are separate things. A space is a logical unit: a team or a person, with its secrets, limits, variables and schedule default. A space has one or more sources.

- **Source.** A clone of a repository. Its workflows live in an agreed folder, pero/, at the root of the clone. The daemon reads only that folder and ignores the rest of the repository.
- **A space folder** is either a single source itself or holds several sources as subfolders.
- **Team repository with all workflows:** a space with one source.
- **Data product repositories**, where the workflow, the application and the infrastructure code live together: the team’s space with one source per product.
- **Developer’s personal space:** API-managed; the developer applies workflows to it from personal clones.
- Workflow names are unique within a space. Two workflows with the same name are a validation error.
- **Working directory.** A workdir that starts with ./ is relative to the root of the source the workflow came from, so a data product’s workflow runs the application from its own repository. In that case the application root and the source root are the same folder. Any other workdir is relative to the apps root.

* **Source root for applied workflows.** pero apply sends, together with the file, the path of the clone it was run from. The daemon records it as the source root of that workflow, so a workdir that starts with ./ leads into the developer’s clone and runs the developer’s version of the application. The daemon’s user must be able to read that folder. This works while the developer is on the same machine; applying such workflows over the network port needs another solution in the second wave.
* **Apps root search order.** When a space overrides the apps root, the daemon looks for an application there first and, if it is not found, in the main apps root. A developer clones only the applications being changed.
* pero check and the run view show the full path each step resolved to, so it is always clear which copy of an application ran.

### Space inheritance

A space can have a parent space. A developer’s personal space names the team’s main space as its parent and so works without its own copy of the configuration and without access to secret values.

- **What is inherited:** variables, secrets, pools and the time zone. The child overrides only what it needs, for example a test bucket in place of the real one.
- **Secret values stay hidden.** The developer never sees them; the daemon passes them to a step at start time.
- **The parent is set by an administrator** in the daemon configuration, not by the developer, because it grants access.
- **One level only.** The order is: daemon-wide settings, then the parent space, then the space itself. A parent cannot have a parent.
- **Pools are shared, not copied.** A pool with a limit of two is two for the parent and all its children together.
- **Notifications are not inherited**, so a developer’s test failures do not reach the team’s channel.
- Known risk: whoever can write a workflow can write a step that sends a secret outside. Inheriting secrets means trusting the developer with their use. Development and production must use different secrets.

## API and MCP

The daemon has one API. The CLI, the UI and MCP only translate requests to it. Only the daemon knows the file layout, so file formats can change without breaking clients.

- **Socket by default.** The daemon listens on a Unix socket. File system permissions control access, no tokens are needed on a single machine, and nothing is exposed to the network.
- **Network port** comes in the second wave. It is enabled in the configuration and works only with tokens. It is needed for the coordinator, the UI and agents on another machine.
- **MCP locally:** the pero mcp command starts a short-lived bridge process. The agent talks to it over standard input and output, and the bridge talks to the daemon over the socket.
- **MCP over the network:** through the daemon’s port, with a token.
- **Changes go only through the API.** Reading run folders directly is fine. In an API-managed space nobody writes workflow files past the daemon: that would skip validation, versioning and permissions. In a folder-managed space the files are changed in the folder, and the daemon checks them on reload.

* **Protocol.** HTTP with JSON, the same over the socket and over the port, so the API can be called with curl.

- **TLS on the network port.** The daemon terminates TLS itself: the configuration gives the paths to a certificate and a key. On a non-local address the port does not start without TLS, unless the configuration explicitly allows an insecure port, for example behind a proxy or a VPN. Pero does not issue certificates. The socket and localhost need no TLS.

| Group | Commands |
| --- | --- |
| Workflows | list; show; preflight check; apply, change or delete (API-managed spaces); approve or reject a draft (second wave); pause and resume the schedule |
| Runs | start with parameters; start for a period (second wave); rerun from a step; resume; cancel; list runs; show a run; step logs, also following from a position; statistics and compare two runs (second wave) |
| Daemon | load and pools; reload files; advise limits (second wave); secret names; space variables |

### Investigation commands

- **Show a run:** the context with parameters, who started it, the workflow version and the interval; for each step, all attempts with times and the failure reason.
- For each step the daemon records the exact command, the working directory, the machine and the non-secret variables passed to the step.
- **Step logs:** the command returns the tail, for example the last 200 lines, and searches the text. The whole log is never returned, because it can be very large.
- **Statistics:** second wave, the typical duration of a step or a workflow from history, and deviation from it.
- **Compare two runs:** second wave, differences in YAML, parameters and step durations.

* **Following a log.** A request returns the lines after a given position. A client polls every one or two seconds; there is no streaming connection.
* **Deleting a workflow.** In a folder-managed space the file is removed in the repository or the folder; in an API-managed space there is a delete command. The run history stays and is archived by the retention rules.

## State and history

- By default state is stored in files, with no database. For several machines state can move to Postgres: option B in the later waves document.
- Every workflow run has its own folder, and in it every step has its own subfolder with a state file, possibly with a manifest.
- From the second wave the history archive is stored as Parquet. DuckDB is used for reading and analysis; there are no separate DuckDB files.
- Archiving and cleanup of old runs are done by a system workflow, not by user hooks. Details in “Cleanup and retention”.

### Run folder

- Every workflow run has a folder named by the run id. The id starts with the start date and time in UTC and ends with a short unique suffix, for example 2026-12-25T03-00-00Z\_k7f2. Folders sort by time simply by name, and the name has no colons.
- It holds a copy of the YAML the run started with, the run state file and a subfolder per step.
- A step subfolder holds its state, logs, the result file from the wrapper and output files for later steps.
- A run finishes on the YAML version it started with. A new version applies from the next run.
- Workflow version history comes from the copies in run folders; it is not kept separately.

### State files

Every file has exactly one writer, so no locks are needed.

| File | Where | Written by |
| --- | --- | --- |
| Run state | Run folder | Daemon |
| Step state | Step folder | Daemon |
| Step result | Step folder | Wrapper |

- Writes always go through a temporary file and a rename. A half-written file never exists, even if the daemon dies mid-write.
- **Step statuses:** waiting, running, success, failed, skipped, not run, waiting for retry, lost, reused.
- **Run statuses:** queued, running, needs attention, success, failed, cancelled.
- Step state keeps a list of attempts. Each attempt has a start time, an end time, an exit code and a reason.
- **Failure reason** is a separate field: non-zero exit code, timeout, result check failed, stopped manually.

* **Skipped and not run are different.** Skipped means the step’s condition was not met. Not run means an earlier step failed, and the reason is recorded.
* **Needs attention.** A run gets this status when a lost step is not safe to restart. The run waits for one of two commands: resume, which runs that step again on the caller’s responsibility, or cancel. Entering this status fires the failure hook.

### Rerun from a step

The command reruns the chosen step and all steps after it, based on an old run.

- The daemon creates a new run. The old run is not changed; both stay in history.
- Steps before the chosen one are not executed. They get the status “reused” and point to the results from the old run.
- The new run takes the current YAML version, that is, the new task logic.
- The interval is taken from the old run, so the task works on the same period.
- The rerun goes through the daemon, so limits, pools and history apply. Running a task by hand as a CLI command gives none of that.

### Cleanup and retention

Cleanup is done by a system workflow, not by the daemon itself and not by a separate service.

- Once a day a system workflow runs the pero prune command from the same binary. The process is short and exits when done.
- Rules are set in the configuration: how many days to keep logs, how many days to keep run folders, and a maximum size on disk.
- In the first version cleanup only deletes. From the second wave, old runs are compacted into the Parquet archive before deletion.
- Cleanup never touches active runs.
- Every cleanup is visible in history: when it ran and how much space it freed.

* **The system space.** A built-in, API-managed space named system holds the system workflows. The daemon creates it at first start and puts the prune workflow there from a definition embedded in the binary. Nothing has to be set up by hand.
* Only an administrator can see and change the system space. It appears in the dashboard like any other space, so the cleanup history is visible.
* To change the cleanup schedule, an administrator applies a new version with pero apply. The daemon writes its embedded definition only when the workflow is missing and never overwrites a changed one.

## Workflow definition

- Declarative, one YAML file per workflow.
- The file holds steps, dependencies between them, the schedule, and for each step its environment and command.
- The daemon does not need to run third-party code to learn which workflows exist.
- An agent can easily generate, fix and validate such a file.
- Workflows are mostly static. Dynamic logic lives inside tasks, not in the orchestrator.

* **Format version.** Workflow YAML and state files carry a format version number, so a newer daemon can read older files.
* **Unknown fields are rejected.** Validation fails on a field it does not know, so a typo such as timout is an error and not a silently missing timeout.
* **The first version rejects second-wave fields**, for example when. Ignoring them would run a step that should have been skipped.

### Example workflow (format draft)

A draft for review. Field and environment variable names are working names.

The example shows the full format, including second-wave fields: when, trigger, start and poll, catchup. The first version rejects them.

```yaml
name: portal-export
description: Daily data export from the portal
# no version field here: the daemon assigns the workflow version
vars: [PORTAL_API_URL]   # space variables this workflow requires, checked by pero check

schedule:
  cron: "0 3 * * *"
  timezone: Europe/Warsaw
  enabled: true          # schedule pause
  catchup: false         # catch up on missed intervals
  max_catchup: 7

concurrency:
  max_runs: 1            # how many runs at once
  on_overlap: skip       # skip or queue (queue of one)

defaults:                # for all steps, a step can override
  timeout: 10m
  retries:
    attempts: 3
    delay: 30s
    backoff: 2           # delay multiplier

steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check   # optional, run only by pero check
    check:               # result check
      file: result.json
      schema: schemas/fetch.schema.json

  - id: decide
    needs: [fetch]
    workdir: tasks/portal
    run: uv run decide.py        # writes route to its output.json
    timeout: 1m

  - id: scrape
    needs: [decide]
    when: { step: decide, key: route, equals: full }
    pool: browsers
    workdir: tasks/agent
    run: npx scrape-agent
    timeout: 30m
    safe_to_restart: false

  - id: transform
    needs: [decide]
    when: { step: decide, key: route, in: [full, light] }
    workdir: tasks/remote
    start: ./start_job.sh        # writes the job id to a file
    poll:
      run: ./check_job.sh        # 0 done, 10 still running, other = failure
      interval: 60s
    timeout: 3h

  - id: publish
    needs: [scrape, transform]
    trigger: any_success         # all_success (default), any_success, always
    workdir: tasks/portal
    run: uv run publish.py

on_success:
  - run: ./archive_files.sh
on_failure:
  - run: ./quarantine_files.sh
always:
  - run: ./cleanup.sh

notify:                  # fires on a state change, not on every run
  failed:
    - run: ./notify_slack.sh
    - run: ./start_investigation_agent.sh
  recovered:
    - run: ./notify_slack.sh
  stalled:               # did not start or runs much longer than usual
    - run: ./notify_slack.sh
```

What every step receives through environment variables (working names):

| Variable | Meaning |
| --- | --- |
| PERO\_RUN\_ID | Run id |
| PERO\_OUTPUT\_DIR | Folder where the step writes its result |
| PERO\_INPUTS\_DIR | Folder with the results of earlier steps |
| PERO\_INTERVAL\_START | Start of the run interval |
| PERO\_INTERVAL\_END | End of the run interval |

Hooks also receive the workflow name, the failed step and the path to the run folder.

Pools, the global limit and a space’s default notifications are set in the daemon and space configuration, not in the workflow file. The space is defined by where the workflow was loaded from: a source of a folder-managed space, or the space named in pero apply.

### Parameters, context and variables

All of these only travel to tasks as values. There are no templates in YAML: the command runs through a shell and values are substituted as environment variables.

- **Workflow parameters.** A block in YAML: name, type, default value, description. Types: string, number, boolean, choice from a list.
- **Overrides on a manual run.** The UI builds a form from the parameter definitions, and an agent sees them through MCP. The daemon checks types before the start.
- Each parameter is available to a step as a variable PERO\_PARAM\_ plus the parameter name.
- From the second wave, the when field can compare not only a step result but also a parameter. This lets a manual run switch on a branch that is normally skipped.
- **Run context.** At start the daemon puts a context file into the run folder: id, workflow version, scheduled time, actual start time, interval, attempt number, who started it and how, and parameters with overrides. A step gets its path in PERO\_CONTEXT\_FILE. The most used values are also passed as separate environment variables.
- Run parameters stay in the run folder, so it is always clear what the run used.
- **Space variables.** Non-secret key and value pairs in a space file, for example an API address or a bucket name. All of them are passed to every step in the space as variables PERO\_VAR\_ plus the key name. They are visible in the UI, through MCP and in the run context.

```yaml
params:
  full_refresh:
    type: bool
    default: false
    description: Reload all data
  region:
    type: choice
    choices: [eu, us]
    default: eu

steps:
  - id: wipe
    when: { param: full_refresh, equals: true }
    run: uv run wipe.py --region $PERO_PARAM_REGION
```

**Variables and parameters are different things.** A variable belongs to the environment: it differs between development and production, so it is set outside the repository, in the main configuration file or in a space’s settings, where a space can override a global variable or add its own. A parameter belongs to the workflow: it is declared in the YAML with a default and can be overridden for a run. There is deliberately no third level of variables inside a workflow. If one workflow needs its own environment-dependent value, the space defines a variable with a different name.

### Workflow version

- The version is an integer, with no major, minor and patch parts.
- The version is not a field in the YAML. The daemon assigns it and keeps it in the data root, the same way in both management modes.
- The daemon computes a hash of the workflow file. Whenever it accepts a workflow whose hash is new, through apply or on reload of a folder, the version goes up by one. So the number in the daemon never differs from what actually runs.
- The version and hash are stored in every run together with the YAML copy.

* **Accepted copy.** Whenever the daemon accepts a workflow, it stores a copy of the file in the data root, next to the version and the hash. Runs always start from this copy, never directly from the space folder.
* In a folder-managed space a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives.
* In an API-managed space the accepted copy is the workflow file itself.
* The daemon keeps only the latest accepted copy. Older versions are found in the run folders.

### How the daemon learns about changes

- In an API-managed space changes come through pero apply: the daemon validates the YAML, writes the file and knows about it at once.
- For a folder-managed space there is a reload command and a check of file dates every half a minute.
- The daemon does not care where a file came from: git, S3 or a manual copy. Git stays an outside concern.
- Third wave: when workflows live on S3, the daemon keeps a local copy and syncs it periodically. The schedule works without the network.

* **Who owns the workflow files.** Each space has one management mode. The default is the folder mode: the space folder is the source of truth and is kept from outside, usually by git, and through the API its workflows can be read, validated and run but not changed. The other mode is API: the daemon owns the files, and agents create and change workflows through the API, for example in a sandbox space.
* In a folder-managed space that follows the main branch an agent proposes a workflow as a branch and a pull request. The pull request is the draft, and merging it is the approval. Change history and rollback come from git.
* The sync stays outside the daemon: something runs git pull and then the reload command, for example a system workflow.
* The daemon assigns the workflow version in both modes, as described in “Workflow version”. Draft mode and the version check on change requests apply to API-managed spaces.

### Preflight check

The pero check command tests a workflow before it is deployed. It runs against a specific space on a specific daemon, because that is where the environment, the secrets and the applications are. It is also available through MCP.

- **Layer 1, the file.** Syntax, unknown fields, dependency cycles, a valid cron expression and time zone, parameter defaults that match their types.
- **Layer 2, the environment.** Every secret a step names exists in the space or its parent, without showing values. Every space variable the workflow lists in its vars field exists. Every pool exists. Every working directory exists. The program of every command, hook and notification is found in the PATH the step will get. Schema files for result checks exist.
- **Layer 3, the application.** A step can have an optional probe command, for example the same program with a check flag. It runs in the step’s environment, with its secrets and a short timeout, and tests what the application needs, such as access to a database or an API. The logic stays in the task, and the application must make its probe free of side effects.
- **Gate on reload.** When a folder-managed space changes, for example after git pull, the daemon runs layers 1 and 2 on the changed workflows by itself. If a workflow fails, the daemon does not accept the new version, keeps the last valid one and sends a notification. Probes run only when pero check is called.
- pero apply runs the same layers 1 and 2 before it writes.

### Development on a shared machine

When several developers must test on one machine, for example because only it can reach the databases, they share one daemon and each has a personal space.

- The daemon knows nothing about git branches. A space is a name and a folder to read.
- A developer’s space is API-managed: its files belong to the daemon and nobody edits them by hand. The developer works in a personal clone on a branch and sends workflows to the personal space with the pero apply command. The daemon checks the caller’s access to that space, validates, writes the file on the caller’s behalf, increments the version and records who made the change.
- Different developers test different branches at the same time, and nobody switches a branch for anyone else.
- A production space points to a folder synced from the main branch. Git is the source of truth for production.
- Agents change workflows the same way, through MCP, and only in the spaces their identity has access to.
- A space can override the apps root, so a personal space runs that developer’s version of an application.
- One shared daemon gives shared limits and pools and one dashboard.
- If a saved file does not pass validation, the daemon rejects it, shows the error and keeps the last valid version.

### Pausing a workflow

- **Pause and resume** are API commands on one workflow. The daemon stores the paused state in the data root and does not touch the YAML.
- **Space default.** The daemon configuration says for each space whether schedules are on or off by default. Production spaces have them on. A developer’s personal space has them off; otherwise every copy of the same workflows would fire in every space.
- In a space with schedules off, the developer resumes only the workflows under test.
- A workflow runs on schedule only if the YAML field enabled is true and the workflow is not paused.
- A pause stops only the schedule and run\_after triggers. A paused workflow can still be started manually.

## Steps

- Every step is a command-line (CLI) command.
- Steps use local environments: pyenv for Python, equivalents for JavaScript, possibly Rust.
- A step can be an agent, for example one with access to a headless browser.

### Passing data between steps

- The orchestrator does not pass or build parameters dynamically.
- Through environment variables a step gets two paths: where to write its result and where the results of earlier steps are.
- The orchestrator does not care about file contents.
- Benefits: easy to debug, and a single step can be rerun because its input files are still there.

### Reliability

- **Timeout** for every step, required.
- **Result check**, optional: the file exists and matches a schema. If the check fails, the step counts as failed. This matters most for agents, which can exit with code zero after doing nonsense.
- **Retries:** number of attempts, delay, and a multiplier that grows the delay.
- **Stopping.** On cancel or timeout a step first gets a termination signal and time to finish its work: 1 minute by default, configurable per step. If the step has not exited, the whole process group is killed.

### Process tracking

- Every step is started through a small wrapper. It starts the command, waits for it and writes a result file into the step folder: exit code and time.
- A step lives separately from the daemon. The daemon records the PID in the state file.
- In normal operation the daemon is the parent process and learns that a step finished from the operating system, with no polling.
- The daemon keeps a folder of active runs: a marker for each run still in progress, created at start and removed at the end. After a restart the daemon reads only these markers and the folders of those runs; it does not touch finished runs. A result file exists: the step finished. No file but the process is alive: the daemon waits and checks the file and the process every one or two seconds. No file and the process is dead: the step is lost.
- For a lost step the YAML field safe\_to\_restart applies. If true, the daemon retries on its own. If false, the run gets the status “needs attention” and waits for a resume or cancel command from a person or an agent.
- File system event subscriptions are not used: they are unreliable on network drives and do not exist on S3.

* **Steps must survive a daemon restart.** By default systemd kills every process a service started when the service stops or restarts. The unit that pero install writes sets KillMode=process, so only the daemon is stopped and running steps live on. The launchd setup on macOS must give the same behaviour, and a failure test checks it on both platforms.
* **Is the process still alive.** PIDs are reused by the operating system, so the daemon records the process start time next to the PID and compares both.

### Logs

- The wrapper captures a step’s standard output and standard error and writes them to one file in the step folder.
- Every line has a timestamp and a stream marker: output or error. Order is preserved within each stream; between the two streams it is approximate.
- Each attempt has its own file; a retry does not overwrite the previous attempt.
- Secrets are masked in the wrapper, because every line passes through it.
- The log size of one attempt is capped, for example at 50 MB. Past the cap the head and the tail are kept and the middle is dropped, with a note of how much was skipped.

### Environments

- The orchestrator does not create environments or install dependencies.
- A step sets a working directory and a command. The command knows its own environment: uv run, npx, or a path to a specific Python.
- Environment folders are prepared in advance, outside the orchestrator.

* A step command runs through sh.
* A step’s working directory is relative to the apps root from the configuration, or to the workflow’s own source when it starts with ./, and never to where the daemon was started.
* A step’s environment is built explicitly: PATH from the configuration, the PERO\_ variables, the space variables and the step’s secrets. A step inherits nothing else from the daemon.
* The pero install command writes the installing user’s current PATH into the configuration, so a step finds the same tools as in that user’s terminal.

## Workflow hooks

Three hooks at the workflow level: on success, on failure, always.

- They are ordinary steps with a command and a timeout that run at the end.
- They are meant for work on the user’s data: move files, archive, clean up.

* **Shared hooks.** Hooks that several workflows reuse are ordinary scripts kept, by convention, in a folder named hooks in the apps root. A workflow refers to one with the working directory hooks and the script as the command. There is no separate mechanism for named hooks.
* A space that overrides the apps root can carry its own hooks folder; the usual search order applies.
* pero check verifies that the script of every hook exists.

### Notifications

- Every hook and every notification event is a list of commands. Entries are independent: if one fails, the others still run.
- Default notifications are set at the space level, in the space’s settings. A workflow’s notify block can extend that list or replace it with its own. Hooks have no space default: they exist only in the workflow, because they work on that workflow’s data.
- Example for a failure: one entry sends a message to Slack, another starts an agent that investigates the problem.
- The investigating agent may read and, possibly, rerun. It submits workflow changes as a draft.
- Hooks and notifications are separate. The on\_success, on\_failure and always hooks run every time, with no silencing; they are for work on data. Notifications live in their own notify block with three events: failed, recovered, and stalled (did not start or runs much longer than usual).
- The daemon itself notices a workflow that did not start or runs much longer than usual; this is the stalled event of the second wave.

* Only the notify block is silenced: it fires on a state change, that is, on the first failure, then stays quiet, then fires once on recovery.
* The failed and recovered events are in the first version. The stalled event needs duration history and comes in the second wave.

- When a workflow fails the check on reload, the daemon sends the space’s default failed notification. The rejected file’s own notify block is not used.

## Intervals and memory between runs

The daemon does not store or carry state between runs of a workflow. Every run starts with a new folder.

- **What an interval is.** A scheduled run covers the period that has just ended: from the previous scheduled time to the current one. A daily 03:00 run on the 10th gets the interval from 03:00 on the 9th to 03:00 on the 10th.
- A manual run without dates gets the last completed interval, the same one the latest scheduled run had or would have had.
- The daemon keeps a small file per workflow with the last scheduled interval. It is needed from the first version, not only for catch-up.
- If the daemon was down at a scheduled moment, the most recent missed run of a workflow still fires at startup, even with catch-up off. Older missed intervals run only with catch-up.

* **Run interval.** Every scheduled run receives the start and end of its interval through environment variables. The task works on that period and remembers nothing. Any interval can be rerun, and several intervals can run in parallel.
* **State from the data itself.** A task can look at its own output on S3 or in a database and work out where to continue. Both ways combine.
* **Cursors and other private state** are kept by the tasks themselves, outside the daemon. A task must save a cursor only after success, otherwise gaps in the data are possible.
* **Catch-up.** Second wave. A workflow field, off by default: after downtime the workflow continues from the current interval. If on, missed intervals run one by one from the oldest, up to a set maximum, within the limit on parallel runs.
* **Manual run for a period:** second wave, a command that runs the workflow for the given intervals, for example to rebuild last week’s data.

### Time zones

- Everything inside is in UTC: run ids, state files, and the intervals a task receives.
- The schedule’s time zone affects only the moment a run fires.
- The default zone is set per space. If it is not set, UTC applies, not the machine’s zone.
- Switch to summer time: if the scheduled time does not exist, the run fires at the next valid moment, once.
- Switch to winter time: if the scheduled time occurs twice, the run fires only the first time.
- On a switch day the interval of a daily workflow lasts 23 or 25 hours. A task must not assume that a day is always the same length.

## Resources and concurrency

Expected load: about a hundred workflows on a machine, pulling data from the internet through APIs, curl or agents and processing it.

- **Global limit** on concurrent steps per daemon.
- **Pools.** A step names its pool, the pool has a limit, and extra steps wait in a queue. Example: a browsers pool with a limit of two.
- **Parallel runs of one workflow.** A field with a maximum, one by default. An extra run waits or is skipped. The queue holds one run.
- **Process group per step.** A timeout kills the whole group: the agent, its browser and all child processes.
- **Measurements.** Second wave. The wrapper writes peak memory and CPU time into the result file. This data goes into history.
- **CLI command advise.** Second wave. From run history it estimates how heavy a workflow is and recommends limits and pool sizes.
- The coordinator will later use the same measurements to decide which machine gets what.

## Platforms

Linux and macOS are supported. Windows is not supported; the workaround is WSL.

- On Linux the memory of the whole process tree is measured through cgroups.
- On macOS the measurement is approximate, which is enough for pool recommendations.

## Access

Through MCP agents read state, start workflows and write new ones themselves.

- **Five access levels (second wave):** reader, runner, draft author, member and administrator. The first version has three of them: reader, member and administrator, as described in “Access to spaces”. The second wave adds two levels between reader and member. The runner reads and runs existing workflows and changes nothing. The draft author does the same and also creates or changes workflows, but only as drafts that wait for approval.
- **Draft mode** for the draft author level: a new or changed workflow does not run until a member or an administrator of that space approves it.
- **Check command:** pero check validates the file and its environment without running the workflow.
- **Spaces.** Every workflow lives in a space, a logical unit for a team or a person with one or more sources. The space defines the owner.
- **Tokens.** Second wave. A token sets a space and an access level. With a token for one space the other spaces are invisible: neither workflows nor history. Tokens live in the configuration file.
- **One check function** in the code: may this subject do this action on this object. In the first version it looks at the operating system user and the mapping in the daemon configuration; tokens come in the second wave. Later a policy engine can sit behind it, for example Cedar or Casbin; both embed in Rust as a library.
- **Audit.** History records who started or changed a workflow.

### Authentication and authorization providers

Two separate interfaces in the daemon, both in place from the first version, so stronger providers can be added later without rewriting other code.

- **Authentication: who is calling.** It takes a request and returns an identity: name, spaces, groups.
- **Authorization: may they do it.** This is the one check function: subject, action, object.
- **First version.** The identity is the operating system user that connected to the Unix socket, and the daemon configuration maps identities to spaces, as described in “Access to spaces”. History records this identity for every start and change.
- **Second wave.** Tokens behind the authentication interface, and the runner and draft levels behind the authorization interface.
- **Later.** An external identity provider, for example OIDC, for signing in to the dashboard, and a policy engine with roles, for example Cedar or Casbin.
- Known limitation: the first version has no draft level, so a member, a person or an agent, changes and runs workflows in its space without approval. The interfaces do not fix this; they make it easy to fix.

### Access to spaces

The daemon acts on behalf of an identity and only within the spaces that identity has access to.

- **Where the identity comes from.** Over the Unix socket it is the operating system user. Over the network port it is a token. Everything after that is the same: one check, the same rights.
- **Mapping.** The daemon configuration lists, for each space, which identities or groups have access and with which level, and names the administrators. An administrator sets this, not the user.
- **Changes through the daemon.** In an API-managed space the daemon writes workflow files itself, on behalf of the caller, increments the version and records the caller in history.
- **Tokens are stored as hashes**, because a step can read the daemon’s files.
- **Dashboard.** The pero ui command prints a link with a one-time key. Without the key its local port serves nothing, so another user on the same machine cannot act through it.
- Known limitation: in a folder-managed space the right to change a workflow belongs to whoever can write to the folder. File system permissions must match the intended access; the daemon does not control them.
- Known limitation: every step runs as the daemon’s operating system user, so a step can read files on disk, including another space’s secrets file. Developers who share one daemon therefore trust each other. Production runs on a separate daemon without personal spaces. Later this is closed by running steps as a separate operating system user per space or in containers.

* **Levels in the first version.** Reader: sees the space, its history and logs. Member: everything inside the space, that is, run, apply, check, pause, cancel. Administrator: all spaces and the daemon settings. The runner level and the draft level with approval come in the second wave, together with tokens.

### Agents working at the same time

- Any number of agents can read state, history and logs at the same time.
- One workflow is changed by one agent at a time. There are no locks: a change request can carry the version it is based on. If the workflow already has a newer version, the daemon refuses, and the agent re-reads the workflow and repeats the change. The base version is optional. An agent working through MCP reads the workflow first and sends it. Nobody has to send it: a request without a base version overwrites, and the last write wins. pero apply from the command line sends none by default; an option passes it when wanted. So that an overwrite is never silent, the answer to every apply says what happened: which version was replaced by which, and who made the previous change and when.
- Different agents change different workflows in parallel.

## Secrets

Secret values appear neither in YAML, nor in state files, nor in logs, nor in the archive.

- A step in YAML names only the secrets it needs.
- At start time the daemon fetches the values and passes them as environment variables to that step only.
- Secrets are bound to a space. A workflow cannot ask for a secret from another space, except one inherited from its parent space.
- **Secret provider**, by analogy with storage providers. To begin with: an env file per space, separate from workflows, readable only by the daemon’s user. Later: the system keychain, an encrypted file, AWS Secrets Manager, Vault.
- Values are masked in logs.
- Through MCP an agent sees only the list of secret names.
- Known risk: an agent allowed to write workflows can write a step that sends a secret outside. Protection: draft mode with approval by a person, which comes in the second wave. In the first version an agent with the member level is trusted like its user.

## UI

The API comes first. The UI and an agent are equal clients on top of it, and the single source of truth is the YAML file.

- **Dashboard:** state of workflows and runs, and logs. It is read-only in the first version; start and stop from the dashboard come later.
- **Workflow editor** with drag and drop, second wave: reads YAML through the API, shows the graph, and saves new YAML through the same validation. A workflow written by an agent opens in the editor, and the other way round.
- Block coordinates are not stored. The graph is laid out automatically from the dependencies.
- **Chat with an agent** in the UI, second wave: a side panel; the agent works through MCP.

* **Stack.** React, built with Vite into static files that are embedded in the Pero binary. Bun installs packages and runs the build; the same project also builds with Node as a fallback. Neither is needed on the machine where Pero runs.
* **No frontend server.** The pages are static and call the daemon’s API directly. There is no Node or Bun server at run time.
* **The pero ui command.** It comes from the same binary, serves the embedded pages on localhost only and forwards API requests to the daemon, because a browser cannot open a Unix socket. It connects to the local socket or, with a token, to a remote daemon’s port. When it stops, the port is gone.

## Implementation stages

Agents do the implementation, so an exact specification of formats is needed.

1. **First version:** daemon, YAML, steps through the wrapper, timeouts, retries, schedule with intervals, run folders, API with CLI and MCP, limits and pools, hooks, notifications on failure and recovery, secrets, workflow parameters, rerun from a step, pause and resume, the preflight check (pero check) with the gate on reload, pero apply, spaces with sources and inheritance, delete-only cleanup (pero prune without the Parquet archive), installation as a service (pero install), the investigation commands (show a run, and step logs with tail, search and following), the audit record of who started and who changed a workflow, a read-only dashboard. The state store interface and the authentication and authorization interfaces are in place from the start.
2. **Second wave:** branching with when, start and poll steps, Parquet archive, measurements and the advise command, tokens with the runner and draft access levels, the network port with TLS, catch-up, the workflow editor, run for a period, running after another workflow, containers (the image field), backup, the heartbeat, the stalled notification, duration statistics, comparing two runs, the chat with an agent in the dashboard.
3. **Third wave:** coordinator, storage on S3, workflows kept on S3, state provider on Postgres.

The larger second and third wave features are described in a separate document, docs/later.md in the repository: branching, start and poll steps, running after another workflow, containers, the archive with backup, and distributed mode. This document covers the first version.

### Build plan for the first version

The project is one Rust workspace. Every agent works in its own crate, so their files do not overlap.

| Step | Part | What it does | Depends on |
| --- | --- | --- | --- |
| 0 | Contracts | Types for workflows from YAML, state files, API requests and responses; schemas for validation | Nothing |
| 1 | Workflow | YAML parsing and validation, which is layer 1 of the preflight check | Contracts |
| 1 | State store | State interface and the file implementation, including the operation “take the run if nobody owns it” | Contracts |
| 1 | Wrapper | Runs a command in a process group, writes the result file, enforces the timeout | Contracts |
| 1 | API, CLI, MCP | Server on the socket, CLI commands, the pero mcp bridge, the investigation commands; first against a stub engine | Contracts |
| 1 | Dashboard | The React pages for viewing workflows, runs and logs, and the pero ui command that serves them on localhost, forwards requests to the socket and prints the link with a one-time key; first against a stub API | Contracts |
| 1 | Config and spaces | Main configuration file and environment overrides, space files, sources, inheritance, space variables, the secret provider with the env-file implementation | Contracts |
| 1 | Access | Authentication and authorization interfaces, the local-user implementation, the mapping of identities to spaces and levels | Contracts |
| 2 | Run engine | Executes one run: steps, dependencies, retries, result check, hooks, notifications, rerun from a step, the needs attention status with resume | Workflow, state store, wrapper, config and spaces |
| 2 | Scheduler | Schedule, intervals, limits and pools, pause and resume, recovery after a restart | Workflow, state store, run engine, config and spaces |
| 2 | Preflight and apply | Layers 2 and 3 of pero check, the gate on reload, pero apply with the workflow version and the source root | Workflow, config and spaces, access, wrapper, state store |
| 2 | Operations | pero prune with the retention rules, the built-in system space with the prune workflow, pero install with the service setup for systemd and launchd | Config and spaces, state store |
| 3 | Assembly | Joins the parts into one binary and replaces the stubs | All parts |
| Throughout | Tests | Acceptance tests from the specification, without reading the code; example workflows; failure tests, for example stopping the daemon mid-step | Contracts |

- Contracts are built first. After that only one owner changes them; the other agents only read them.
- The parts of step 1 are built in parallel.
- Tests are written by a separate agent, not the one writing the code.

The agent process, with the roles, the limits and the merge rules, is described in CLAUDE.md and not here.

## Open questions

- Distributed mode: how the coordinator picks a machine for a workflow.
- The format of the wrapper’s result file and the “still running” exit code for polling.
- The exact format of state files. The YAML format is a draft and awaits review.
- The exact way to measure memory on macOS.
- When to plug in a policy engine for roles and groups.
- Kubernetes and Docker Compose step types and deploying Pero in containers: notes are in the later waves document; details not yet discussed.
- Task code version: how to record exactly which code ran. Options: a Docker image tag, a version file in the component folder, a version command whose output the daemon writes into the step state.

* The name Pero has not been checked for availability on crates.io and GitHub.

# Pero: later waves

This document describes second and third wave features. Nothing here is built in the first version, and first-version validation rejects the YAML fields of these features. The first version is described in the concept.

## Second wave

### Branching

- A step makes the decision itself and writes a small JSON into its folder, for example route with the value full or skip.
- Later steps have a **when** field with a condition on the result of an earlier step.
- Only simple comparisons are allowed in when: equals, not equals, in a list. No expressions and no functions.
- If the condition is not met, the step is marked as skipped. Everything that depends only on it is skipped too.
- Trigger rules for a step where branches join: “all succeeded” (default), “at least one succeeded”, “always” (for cleanup).

### Start and poll steps

For long remote jobs, for example on AWS, a step can have two commands instead of one.

- **Start** launches the remote job, writes its id to a file in the step folder and exits.
- **Poll** is run by the daemon at an interval set in YAML. It reads the id, asks for the status and answers with an exit code: zero means done, a separate agreed code means “still running”, anything else means failure.
- No process hangs between polls, so a job can run for hours.
- A daemon restart is safe: the id is in a file and the daemon simply keeps polling.
- The overall step timeout applies here too.
- For simple cases a command that waits by itself is enough, for example aws ... wait.

### Running after another workflow

A workflow can start not on a schedule but after another workflow finishes successfully.

- The dependent workflow receives the same interval as the run that triggered it.
- The daemon sees the run finish by itself; there are no extra processes or polling.
- If several workflows are listed, the dependent one starts when all of them have succeeded for the same interval.
- Validation forbids cycles between workflows.
- A manual run, a run for a period and a rerun from a step do not start dependent workflows by default. A run parameter “with dependents” enables it.

```yaml
run_after:
  workflows: [portal-export]
```

### Containers

Containers give packaging of a task with all its dependencies, and isolation with resource limits. The daemon itself does not need Docker: without the image field there is no dependency.

- **The image field on a step.** The wrapper builds the container run itself: it mounts the input and output folders, passes variables and secrets, and names the container after the run id and the step.
- On timeout the wrapper stops the container itself, by that name.
- Optional memory and CPU limits per step. Docker measures container memory exactly, also on macOS.
- Nothing changes for the task: the same environment variables and the same folders.

For later:

- **Kubernetes step type.** The daemon runs on its own machine, submits the task to a cluster and tracks the pod status until it finishes. This fits the start and poll mechanism. The daemon reads the pod’s logs as a stream from standard output and writes them to the step folder on its own machine. The pod returns a small step result through the termination message in its status, up to 4 kilobytes, and the daemon puts it into the step result file. The daemon passes small results of earlier steps to the pod as environment variables. Large data is stored by the task itself in its own storage. No shared storage between the daemon and the pod is needed.
- **Docker Compose step.** Several containers for one step: a compose field with a file and the name of the main service. The exit code comes from the main service, everything is torn down afterwards, and every run has its own project name.
- **Deploying Pero in containers.** The daemon, the UI and the coordinator can run in Docker Compose or in Kubernetes. The main way remains a binary on the host. For a daemon in a container, the data folder is mounted at the same path inside and on the host, and access to the Docker socket equals full rights on the machine.

### Archive and backup

The path of a finished run: a folder on disk, then rows in the Parquet archive, then a copy in object storage.

- **Hot runs.** A finished run stays as a folder for a few days, so it is easy to inspect and rerun.
- **Archive.** Cleanup compacts the state of old runs into Parquet: one row per run and one row per step attempt, for example one file per month.
- **What goes into the archive:** statuses, times, failure reasons, run parameters with overrides, workflow version and hash, interval, who started it, and for each step the exact command, working directory, machine and non-secret environment variables. All of it comes from state and context files, not from logs.
- **Logs go neither to the archive nor to the backup.** They are deleted by the retention rules. Exception: for a failed step the archive keeps the last 200 lines of its log, as text in that attempt’s row.
- **Backup.** A system workflow runs the pero backup command and copies to object storage, for example S3: workflow files with configuration, the Parquet archive, and state files of finished runs not yet archived. Finished runs never change, so only new data is copied each time.
- Secrets never go into the backup.
- **Analysis.** DuckDB reads Parquet directly, also from S3, so history can be analysed with SQL from any machine without calling the daemon.

## Third wave

### Distributed mode

The daemon does not know that a coordinator sits above it. To the daemon the coordinator is an ordinary API client, like the UI or an agent. There is no cluster mode inside the daemon.

The path is gradual, and the daemon is never rewritten along the way:

1. One daemon on one machine, fully self-sufficient.
2. The coordinator as a dashboard: it collects state from all daemons and passes start and stop commands. If it dies, the daemons keep working on their own schedules.
3. Option A, the coordinator takes over the schedule: schedules are off on the daemons, and the coordinator picks the least busy machine and calls an ordinary workflow start. At this stage the coordinator becomes critical: if it dies, the schedule stops.

What this needs from the daemon:

- Switching a workflow’s schedule on and off (pause).
- Accepting a run id from outside and refusing one that already exists. This protects against a double start.
- Reporting its load through the API.

Moving a run to another machine:

- Without a coordinator the state of a start and poll step, that is, the remote job id, lives only on the local disk.
- With a coordinator the daemon sends nothing by itself. During its regular polling the coordinator sees the state of such steps through the API and keeps a copy.
- If a machine disappears, the coordinator calls the “take over run” command on another daemon and passes the state in the request. That daemon continues from where the run stopped.
- The coordinator knows the owner of every run.
- A run started from outside is not continued by the daemon on its own after a restart. It waits for a “continue” or “release” command. Its own scheduled runs it continues as usual.
- Known risk: if a machine dies right after starting a job, before the next poll, the coordinator never sees the job id.

Shared storage:

- A run executes on the local disk. Live state is not written to S3 or NFS.
- History from all machines gathers in one place through the pero backup mechanism: state files and the archive are copied to object storage, and logs stay on the machine where the step ran.
- If the network is down, execution does not stop.

### Option B: shared state database

An alternative to option A for several machines. All daemons work with one Postgres database, and the coordinator stays a dashboard and is not critical.

- **State provider.** All daemon access to state goes through one internal interface. By default files sit behind it; for several machines Postgres is switched on, and other SQL databases are possible later. The interface is built in the first version, with only the file implementation at first.
- **What lives in the database:** run and step statuses, attempts, active runs, the last scheduled interval, small step results, remote job ids.
- **What stays as files:** logs and large step files, on the disk of the machine where the step ran.
- **Claiming a run.** When a run is due, every daemon tries to take it with one write to the database. The database guarantees that exactly one succeeds. This protects against a double start.
- **Lease.** The run record holds the owner and the time until which the lease is valid. The daemon renews it every few seconds. If a machine disappears, the lease expires and another daemon takes over the run.
- Daemons do not know about each other; each knows only its store.
- The schedule, machine selection and state copies in the coordinator are no longer needed.
- Cost: the database becomes critical, and the daemon depends on the network for every state change.
- Known risk: a daemon loses its connection to the database while its step is still running, and another daemon has already taken over the run. A rule is needed: a daemon that failed to renew its lease starts no new steps of that run.

# Kickoff task for the main session

Paste the text below into Claude Code at the root of the Pero repository. Before starting, export the tabs to Markdown: Concept to docs/concept.md, Later waves to docs/later.md, and CLAUDE.md and README.md to the repository root. Rename the existing LICENSE file to LICENSE-APACHE.

Three things to set up by hand before starting: install Rust, Bun and the GitHub CLI (gh) and sign gh in, because the main session opens and merges pull requests with it; allow the commands the loop needs in the Claude Code permissions, so that sessions do not stop to ask, and protect the main branch on GitHub so that changes reach it only through pull requests. Require no approving reviews: all sessions use one GitHub account, and an account cannot approve its own pull request. The required status check cannot be chosen yet, because it does not exist until the setup pull request is merged; it is added right after that.

```text
You are the main session of the Pero project, a lightweight workflow orchestrator in Rust.
Your role: lead the development of the first version by starting a separate session for every role.
You do not write or review task code yourself. The only exception is the initial setup in step 1 of ORDER OF WORK.

SOURCE OF TRUTH
- docs/concept.md holds the concept: architecture, decisions, the YAML format draft
  and the build plan for the first version. Read it in full before doing anything.
- CLAUDE.md holds the process: the loop for one task, the roles with their model and effort,
  the finding levels, the limits and the merge rules. Follow it exactly. It is not repeated here.
- docs/later.md describes the second and third waves. Build nothing from it. Read it only when
  a design decision must stay compatible with a later feature.
- If the concept does not define something, do not invent it silently. Write the question to docs/open-questions.md,
  take the simplest decision that does not contradict the concept, and mark it as an assumption.

SCOPE
- Build only the first version from the "Implementation stages" section. The second and third waves are out of scope.
- The state store interface is built from the start, with only the file implementation.
- Platforms: Linux and macOS.

PROCESS STATE IN FILES
- tasks/board.md: the task board. For every task: process step, iteration number, status, dependencies.
  Only the main session writes the board. It lives on a separate branch named board, which holds only this file and the report and is never merged: keep it checked out in your own worktree and commit there directly. Role sessions report in their task folder.
- tasks/<id>/: spec.md, test-cases.md, design-review-N.md, code-review-N.md, integration-N.md, notes.md.
- Sessions share no memory. A role session starts by reading its task folder
  and ends by writing its result there.

ROLES
- Define the six roles as subagent files in .claude/agents/: designer, design-reviewer, acceptance-tester, developer,
  code-reviewer, integration-tester. Each file sets the model and the effort from the Process table in CLAUDE.md.
- Every task has its own git worktree on its own branch, and every role session for that task works there.
  Use isolation: worktree in the role files or create the worktree yourself; check how isolation behaves
  in your Claude Code version before relying on it. Never switch branches in the main checkout.

ORDER OF WORK
1. Create the Rust workspace with crates following the "Build plan for the first version" table, and the task board.
   LICENSE-APACHE is already in the repository. Add LICENSE-MIT and set license = "MIT OR Apache-2.0" for the workspace.
   If LICENSE-APACHE is missing, take its text verbatim from apache.org/licenses/LICENSE-2.0.txt; do not type it from memory.
   The MIT copyright line is: Copyright (c) 2026 The Pero contributors.
   Set up the quality tools right away: rustfmt, clippy with warnings as errors, the test runner
   and a linter for the dashboard code. Make one command, scripts/check.sh, that runs all of them together.
   Wire this command into GitHub Actions: it runs on every pull request, on Linux and macOS. main is protected, so this setup reaches it through a pull request too. Once it is merged, make the check required on main with gh; if your account lacks the rights, record that in docs/open-questions.md for the person.
2. Step 0, contracts: types for workflows from YAML, state files, API requests and responses, schemas for validation.
   This step also takes the technical decisions shared by the whole workspace, for example whether to use an async runtime and which one, and records them in the Code rules section of CLAUDE.md. After approval, contracts are changed only by the contracts owner session, through a separate task.
3. End-to-end skeleton: the daemon, one step, one CLI command, one passing test.
   The skeleton must build and pass after every task.
4. Step 1, in parallel: workflow, state store, wrapper, config and spaces, access, API with CLI and MCP, dashboard.
5. Step 2: run engine, then scheduler; in parallel with them, preflight and apply, and operations (prune and install).
6. Step 3: assembly into one binary and replacing the stubs.
7. Every task goes through the loop in the Process section of CLAUDE.md, from design to merge.
8. Task size: split every part of the build plan into tasks that each fit one pull request a reviewer can read in one session.
   A designer may split a task further; record the new tasks on the board with their dependencies.
9. Run at most 3 tasks at the same time.

THE PERSON
- A person oversees the loop and does not take part in every iteration. Do not wait for them.
- Keep blocked tasks on the board, and open questions and assumptions in docs/open-questions.md.

WHEN TO STOP
- The first version is done when all tasks are closed or blocked, the end-to-end and acceptance tests pass, the lightness budget tests pass,
  and the README has install and run instructions.
- At the end write a report to tasks/report.md on the board branch: what was done, what is blocked, which assumptions were made.

SAFETY STOPS
- If scripts/check.sh is red on main itself, start no new tasks. Open one top-priority fix task and continue only when main is green again.
- If three tasks in a row are blocked for the same reason, stop the loop. Write to tasks/report.md what does not converge and wait for the person.

Start by reading docs/concept.md and CLAUDE.md. If the board branch already exists, continue from the board on it.
Otherwise create the board branch with the task board and begin with step 1 of ORDER OF WORK.
```

# CLAUDE.md

# Pero

Pero is a lightweight workflow orchestrator in Rust, an alternative to Apache Airflow: one daemon, state in files, declarative YAML workflows, steps as CLI commands. Agents are first-class users, through MCP. The goal that outranks every feature is low resource use and few moving parts.

## Source of truth

- `docs/concept.md` holds the architecture, the decisions, the YAML format draft and the build plan. The agent process is described only in this file. Read the sections your task touches before you start. Do not edit it.
- If the concept does not define something, do not invent it silently. Write the question to `docs/open-questions.md`, take the simplest decision that does not contradict the concept, and record it there as an assumption.
- If code and concept disagree, the concept wins. Report the difference as a finding.

* `docs/later.md` describes the second and third waves. Build nothing from it. Read it only when a design decision must stay compatible with a later feature. Do not edit it.

## Scope

Build the first version only: the daemon; YAML workflows; steps through the wrapper; timeouts; retries; the schedule with intervals; run folders; the API with CLI and MCP on the Unix socket; limits and pools; hooks; notifications on failure and recovery; secrets; workflow parameters; rerun from a step; pause and resume; the investigation commands (show a run, and step logs with tail, search and following); the audit record of who started and who changed a workflow; the preflight check (pero check) with the gate on reload; pero apply; spaces with sources and inheritance; delete-only cleanup (`pero prune`); installation as a service (`pero install`); the read-only dashboard (`pero ui`); the state store interface with the file implementation; the authentication and authorization interfaces with the local-user implementation.

Do not build second and third wave features: branching with `when`, start and poll steps, the Parquet archive, measurements and `advise`, tokens and the runner level and the draft level with approval, the network port and TLS, catch-up, the workflow editor, run for a period, `run_after`, containers, backup, the heartbeat, the stalled notification, duration statistics, comparing two runs, the chat in the dashboard, the coordinator, S3 storage, workflows kept on S3, Postgres. Validation rejects the YAML fields of these features.

If the concept describes a feature that the stage list does not place, treat it as undecided: record it in `docs/open-questions.md` and do not build it until a task on the board covers it.

## Repository layout

- `docs/concept.md`: the concept, read-only for agents.
- `docs/open-questions.md`: open questions and assumptions.
- `tasks/board.md`: the task board, written only by the main session. It lives on a separate branch named board, not on main.
- `tasks/<id>/`: `spec.md`, `test-cases.md`, `design-review-N.md, code-review-N.md, integration-N.md`, `notes.md`.
- `tests/acceptance/`: acceptance tests. Developers do not edit them.
- `scripts/check.sh`: build, formatting, linter and tests in one command.
- `.claude/agents/`: the six role definitions.
- Crates: one Rust workspace, one crate per part of the “Build plan for the first version” table. The main session lists the crates here once the workspace exists.
- Dashboard: React, built with Vite and Bun into static files that are embedded in the binary.

## Commands

- `scripts/check.sh` must pass before every code review and before merge.
- `cargo build --workspace`
- `cargo test --workspace`
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`

## Design rules

These hold everywhere. A change that breaks one is a P1 finding at least.

- Only the daemon knows the file layout. The CLI, the dashboard and MCP are thin clients of one API: HTTP with JSON over a Unix socket.
- The configuration names three roots: spaces, apps and data. The daemon writes only into the data root.
- A space is a logical unit with one or more sources. A source is a repository clone whose workflows live in its pero/ folder. The folder is the source of truth: the daemon reads it and knows nothing about git. Workflow names are unique within a space. In a folder-managed space the API does not change workflow files. In an API-managed space only the daemon writes them, on behalf of the caller, and it increments the version; such a space keeps its workflow files in the data root.
- Settings: an environment variable with the `PERO_DAEMON_` prefix overrides the TOML file, and the file overrides the built-in default. The file is optional. Space settings live in one small file per space next to the main file, never in the repository. The order is: built-in default, main file, parent space, the space’s own file.
- All state access goes through the state store interface, which already includes “take the run if nobody owns it”.
- Identity and permission checks go through the authentication and authorization interfaces. In the first version the identity is the operating system user on the socket, and the daemon configuration maps identities to spaces with a level: reader, member or administrator. The daemon acts only within the spaces the caller has access to.
- Every state file has exactly one writer: the daemon writes run state and step state, the wrapper writes the step result. Writes go through a temporary file and a rename. No locks.
- Workflow YAML and state files carry a format version. The workflow version is not a YAML field: the daemon keeps it in the data root and increments it whenever it accepts a workflow with a new content hash. Validation rejects unknown fields. A workflow version that fails the preflight check is never accepted: the daemon keeps the last valid version. It stores a copy of every accepted workflow in the data root, and runs start from that copy, never directly from the space folder.
- Logic lives in tasks, not in the orchestrator. No templates, expressions or functions in YAML. Values reach a step as environment variables with the `PERO_` prefix.
- A step is a command run through sh, in a working directory relative to the apps root, or to the workflow’s own source when it starts with ./, with an explicitly built environment. It inherits nothing else from the daemon. A space’s own apps root is searched first, then the main apps root. For an applied workflow the source root is the clone path that pero apply sent. The resolved path is recorded in the step state. The orchestrator does not create environments or install dependencies.
- Every step runs through the wrapper, in its own process group. Stopping sends a termination signal, waits 1 minute by default, then kills the whole group.
- Steps survive a daemon restart. The service setup must not kill them (`KillMode=process` under systemd). The liveness check compares the PID and the process start time.
- No file system event subscriptions. The operating system reports a finished child. Workflow file changes are found by the reload command and a periodic check of file dates.
- After a restart the daemon reads only the active run markers, never the whole history.
- Everything inside is UTC: run ids, state files, intervals. A run id starts with the UTC start time and has no colons, for example `2026-12-25T03-00-00Z_k7f2`. A scheduled run covers the interval that has just ended.
- Hooks run every time. Notifications are a separate `notify` block that fires on a state change. Only notifications have a space default; hooks exist only in the workflow.
- A pause stops the schedule only. The paused state is stored in the data root, not in the YAML.
- Secret values never appear in YAML, state files, logs or the archive. The wrapper masks them in logs.
- The daemon does not know about other daemons or a coordinator. There is no cluster mode.
- Linux and macOS only. Keep platform differences in one small module.
- Lightness budget, checked by tests: an idle daemon with 100 workflows uses at most 30 MB of memory and close to zero CPU, and starts in under one second. One binary, no database, no extra services, and a new dependency only when it clearly earns its place.

## Code rules

- Outside tests there is no `unwrap`, `expect` or `panic`. Errors in library crates are typed.
- `unsafe` is forbidden. The only exception is the platform module, with a written reason next to the code.
- Time never comes straight from the system. Code takes it from a clock that tests replace, and tests never wait for real time.
- Tests do not use the network and work in temporary folders.
- Code, comments and documents are in English.
- Technical decisions shared by the whole workspace are taken once, in the contracts step, and recorded in this file: for example whether to use an async runtime and which one. A single crate does not decide such things for itself. The lightness budget is the first criterion.

## Process

Sessions share no memory. The main session works from `tasks/board.md`. A role session starts by reading its task folder and ends by writing its result there; the main session tells it the task id and the step.

| Step | Role | Model | Effort |
| --- | --- | --- | --- |
| 1. Design: decisions, specification, test cases | Designer | Fable | xhigh |
| 2. Design review | Design reviewer | Fable | xhigh |
| 2a. Acceptance tests, from the approved specification | Acceptance test author | Fable | high |
| 3. Development | Developer | Fable | medium |
| 4. Code review | Code reviewer | Fable | xhigh |
| 5. Integration tests | Integration tester | Opus | high |
| 6. Merge into main | Main session |  |  |

What each role leaves behind, in the task folder `tasks/<id>/` unless stated otherwise. N is the iteration number.

| Role | Writes | Starts with a verdict line |
| --- | --- | --- |
| Designer | `spec.md` and `test-cases.md` | No |
| Design reviewer | `design-review-N.md` | Yes |
| Acceptance test author | The tests in `tests/acceptance/`, and a list of them in `notes.md` | No |
| Developer | The code in the task’s crate, the pull request, and what was done in `notes.md` | No |
| Code reviewer | `code-review-N.md` | Yes |
| Integration tester | `integration-N.md`, with the output of everything that failed | Yes |

A verdict line is the first line of the file and is exactly `Verdict: approved` or `Verdict: changes requested`. The findings follow, each with its level and a reference to the specification or the concept. The main session moves the task by the verdict line alone and does not interpret the rest.

### Roles and the loop

- Stay in your role. A developer does not change a test to make it pass. A reviewer and the integration tester record findings and fix nothing.
- Each role file in `.claude/agents/` sets the model and the effort from the table above.
- Work inside the crate your task owns. If you need a change elsewhere, record it as a task.
- Contracts are changed only by the contracts owner session, through a separate task. Other crates read them.
- Every task has its own git worktree, branch and pull request. The developer opens the pull request. Never switch branches in the main checkout.
- A person oversees the loop and does not take part in each iteration. Do not wait for them: block the task, write down why, and take the next one that does not depend on it. A person reviews the blocked tasks when convenient.
- No real secrets in the repository or in tests.

### Findings and limits

- Finding levels: P0 does not work, loses data or breaks security. P1 contradicts the specification or the concept. P2 is a significant flaw in quality, reliability or tests. P3 is minor and goes to the backlog. Every finding carries a level and a reference to the specification or the concept.
- Code review loops with development until all P0, P1 and P2 findings are closed.
- No more than 3 design review iterations per task. If the design is still not approved, the task is blocked.
- No more than 5 code review iterations per task.
- If only P2 findings remain after 5 code review iterations, they are recorded as separate tasks and the task is closed.
- If P0 or P1 findings remain after 5 iterations, the task goes back to design once, with the list of findings. If they remain again after the second pass, the task is blocked with a short note on what does not converge.

### Tests

- Acceptance tests for a task are written by the acceptance test author right after the design is approved and before development, from the approved specification and without reading the implementation code. They are frozen: a change goes through specification review.
- A failed integration test is a P0 or P1 finding. The task goes back to development and through code review again, and that round counts toward the same 5 iterations.
- A test that fails and then passes on a rerun without code changes is flaky, not a finding. It is rerun once, and the flakiness is recorded as a separate task.
- If a failure comes from already merged code of another task, a separate top-priority fix task is opened and the current task waits for it.
- Integration from day one: first an end-to-end skeleton of the daemon, one step and one command. It must build and pass after every task.
- `scripts/check.sh` also runs in GitHub Actions on every pull request, on Linux and macOS.

### Merge

- Only the main session merges, one pull request at a time, after the integration tests pass and `scripts/check.sh` is green.
- Before merging, the branch is updated with the latest main, and the check runs again if main has changed. After merging, the branch and the worktree are deleted and the task is closed on the board.
- main stays fully protected: nothing reaches it except pull requests with a green check, the initial setup included.
- Task folders travel with the task branch and reach main through the task’s pull request.

### Main session and the board

- The main session writes no task code, except the initial setup of the workspace, the check command and CI.
- Only the main session writes the board. The board lives on its own branch, board. That branch holds only `tasks/board.md` and the report, and is never merged anywhere. The main session keeps it checked out in its own worktree and commits there directly.
- The board records what is in progress, at which step, at which iteration, and which tasks are blocked.
- A restarted main session continues from the existing board.

* At most 3 tasks run at the same time. A task fits one pull request that a reviewer can read in one session.
* If `scripts/check.sh` is red on main itself, no new task starts until one top-priority fix task has made main green again.
* If three tasks in a row are blocked for the same reason, the loop stops. The main session writes what does not converge to `tasks/report.md` and waits for the person.

# README.md

# Pero

Pero (Ukrainian for “feather”) is a lightweight workflow orchestrator written in Rust, an alternative to Apache Airflow for one machine or a few.

**Status: design stage.** Nothing is released yet. The first version is being built, and this file will get install and run instructions when it is ready.

## Why Pero

- One binary and one daemon. No database and no extra services: state lives in plain files.
- A lightness budget that tests check: an idle daemon with 100 workflows uses at most 30 MB of memory and close to zero CPU, and starts in under one second.
- Declarative YAML workflows. A step is an ordinary command-line command, and the logic lives in the tasks, not in the orchestrator.
- Built for agents as well as people: one API, with the CLI, MCP and a read-only dashboard as thin clients.
- Linux and macOS.

## What a workflow looks like

The format is a draft and may change.

```yaml
name: portal-export
description: Daily data export from the portal

schedule:
  cron: "0 3 * * *"
  timezone: Europe/Warsaw

defaults:
  timeout: 10m
  retries:
    attempts: 3
    delay: 30s

steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]

  - id: publish
    needs: [fetch]
    workdir: tasks/portal
    run: uv run publish.py

notify:
  failed:
    - run: ./notify_slack.sh
```

## First version

- The daemon, with a schedule, intervals, timeouts and retries.
- A folder per run, with state, logs and step results as files.
- An API on a Unix socket, with a CLI and an MCP bridge on top of it.
- Spaces for teams and people, with variables, secrets, pools and inheritance.
- A preflight check, `pero check`, and `pero apply` for API-managed spaces.
- Hooks, and notifications on failure and recovery.
- Rerun from a step, pause and resume.
- A read-only dashboard, `pero ui`.
- Cleanup with `pero prune` and installation as a service with `pero install`.

Branching, containers, the history archive and distributed mode come later.

## Documents

- `docs/concept.md`: the architecture, the decisions and the build plan for the first version.
- `docs/later.md`: the second and third waves.
- `CLAUDE.md`: the design rules, the code rules and the process the agents follow.

## How it is built

Claude Code agents implement Pero. Every task goes through design, design review, acceptance tests, development, code review and integration tests, each in a separate session, and a person oversees the loop. The process is described in `CLAUDE.md`.

## License

Licensed under either of the following, at your option:

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT license (`LICENSE-MIT`)

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Pero by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

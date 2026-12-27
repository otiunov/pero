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

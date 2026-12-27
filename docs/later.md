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

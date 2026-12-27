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
- `docs/kickoff.md`: the prompt that starts the main session.

## How it is built

Claude Code agents implement Pero. Every task goes through design, design review, acceptance tests, development, code review and integration tests, each in a separate session, and a person oversees the loop. The process is described in `CLAUDE.md`.

## License

Licensed under either of the following, at your option:

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT license (`LICENSE-MIT`)

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Pero by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

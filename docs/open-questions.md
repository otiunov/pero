# Open questions and assumptions

Questions the concept does not answer, with the assumption taken so that work could go on. A person reviews this file when convenient. An entry stays here after it is answered, with the answer added.

Each task appends under its own heading, `## <task id>`. Entries are either a **Question** with the **Assumption** taken, or a **For the person** note that needs an action only a person can take.

## 000-setup

- **Question:** what are the crates called? The concept names the parts but not the crates. **Assumption:** one crate per part of the build plan, named `pero-` plus the part: `pero-contracts`, `pero-workflow`, `pero-state`, `pero-wrapper`, `pero-api`, `pero-dashboard`, `pero-config`, `pero-access`, `pero-engine`, `pero-scheduler`, `pero-preflight`, `pero-ops`, and `pero` for the assembly binary. The acceptance tests are the crate `pero-acceptance` in `tests/acceptance/`.
- **Question:** where does the platform module live? `CLAUDE.md` asks for one small module but the build plan has no part for it. **Assumption:** undecided in the setup; task 010-contracts-foundation decides it with the other workspace-wide decisions.
- **Question:** where does the React project live? **Assumption:** inside the dashboard crate, in `crates/pero-dashboard/ui/`, so the dashboard tasks stay inside their own crate.
- **Question:** which linter does the dashboard use? **Assumption:** Biome, for linting and formatting in one development dependency, plus the TypeScript compiler for types. `bun run check` in the dashboard folder runs the linter, the type check and the build; the dashboard tasks add their tests to that script.
- **Question:** does `scripts/check.sh` work without Bun? The concept says the dashboard also builds with Node as a fallback. **Assumption:** the check requires Bun; the Node fallback is for building only, and the dashboard project uses nothing Bun-specific.
- **Question:** which Rust version? **Assumption:** the toolchain is pinned in `rust-toolchain.toml` to the stable release current at setup, 1.101.0, so the linter gives the same result locally and in CI. Raising it is a separate small task.
- **Question:** may the crates be published? The concept says the name Pero is not yet checked on crates.io. **Assumption:** `publish = false` for the whole workspace until a person has checked the name.
- **Question:** how is `isolation: worktree` used? **Assumption:** it is not used. In Claude Code 2.1.352 it creates a new worktree for every launch, from the default branch, so the role sessions of one task could not share a branch. The main session creates one worktree per task in `.worktrees/<id>` inside the main checkout, where the permission allowlist applies, and gives its path to every role session.
- **Question:** how do task branches avoid conflicts in this file? **Assumption:** `.gitattributes` gives it the union merge, which keeps the lines of both sides when a branch is updated with main.
- **Question:** what happens when a developer finds an acceptance test that contradicts the approved specification? `CLAUDE.md` says a change goes through specification review but names no steps. **Assumption:** the developer records the defect in `notes.md`; the design reviewer writes `test-change-N.md` with a verdict line; on approval the acceptance test author makes the change, and the main session records the new commit on the board.
- **Question:** when is a design review approved? `CLAUDE.md` gives the rule for code review only. **Assumption:** the same rule: approved when no P0, P1 or P2 finding is open.

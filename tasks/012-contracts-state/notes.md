# 012-contracts-state: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 012-contracts-state` of `docs/open-questions.md` with the assumptions A1 to A20.

What goes beyond the literal board line, each as an assumption:

- A command of a hook or of a notification gets a step state and a step result like a step, under a key such as `on_failure.0` (`StepKey`, assumption A9).
- The run state lists the accepted cancel and resume requests, with who and when (A14).
- The accepted workflow record also says through what the workflow was accepted and which file it was read from (A18).

Values that stay plain because their type belongs to a task that is not merged, or to no task yet:

- `RunContext::params`: the values are `serde_json::Value` and the names plain strings, until 011 defines a type for a parameter value.
- `Invocation::command` is the text of the command, and `CommandList` names the hooks and the notification events on the state side; neither uses a type of 011.
- `ProcessRef::start` is an opaque `u64`; 014 decides what the number is.
- `Actor::User::name` is the name of the identity as a plain string; the access tasks decide what an identity is called.
- The workflow version is a plain `u32`.

Proposed new task, in `spec.md`, section 10: `015-contracts-log`, the format of a step log line, which the wrapper writes and the state store reads.

### How the behaviour was checked

Every statement of section 6 and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. The check reads the examples E1 to E9 and C1 to C20 out of `spec.md` itself, so the texts in the specification are the texts that the implementation wrote.

Three things the checks found, all recorded in the specification:

- `serde`’s derive ignores extra members next to the tag of a variant without members, also with `deny_unknown_fields` (section 8, first note; statements F9 and V5).
- A derived reader of the format version also accepts a list, so `[2]` would be reported as a newer format (section 8, second note; statement F8).
- A documentation comment on a variant of an enum without members changes the shape of its JSON Schema (section 8, third note; statement S4 allows both shapes).

### Scratch files

The throwaway implementation is the package in `target/design-012/` of this worktree: `src/lib.rs` and the tests in `tests/`, of which `tests/cases.rs` follows the numbers of `test-cases.md`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-012/`.

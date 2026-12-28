# 020-skeleton: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 020-skeleton` of `docs/open-questions.md` with the assumptions A1 to A18.

### Probes

Run in a throwaway Cargo workspace under `target/design-020/bindep-probe/`, with Cargo 1.101.0 on macOS, to settle how an acceptance test finds the `pero` executable (decision D12):

- A dependency with `artifact = "bin"` is refused: it needs the unstable `-Z bindeps`.
- A test executable of the acceptance package is at `target/debug/build/<package>/<hash>/out/<name>-<hash>`, so the binary of another package is not at a fixed place relative to it, and `cargo test -p <acceptance package>` alone does not build that binary.
- A nested `cargo build --message-format=json` started by a running test works: it does not block on the build lock, takes about 30 ms when the binary is fresh, builds it when it is not, and names the executable in a `compiler-artifact` message. `cargo build --workspace --bin <name>` builds only that binary.
- At run time a test has `CARGO` and `CARGO_MANIFEST_DIR` in its environment.

Nothing else was prototyped. The other seams rest on documented behaviour of the crates of `[workspace.dependencies]`: `hyper` 1 HTTP/1 connections need no `Send` and run under `spawn_local`; `tokio::net::UnixStream::peer_cred` gives the user id of the peer on Linux and macOS; `tokio::process::Command::process_group(0)`; `tokio::runtime::Builder::build_local` is stable in Tokio 1.55 and `enable_time` needs the feature `time`.

### Leftover

- `target/design-020/` in the task worktree: nine small source files of the probe, 32 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.

No process was left running: the probes started only `cargo`, which ended by itself.

## Design review, iteration 1

Written: `design-review-1.md`. What was run is in its section “Experiments”.

### Leftover

- `target/review-020/probe/` in the task worktree: ten small source files of the nested build probe, 40 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.
- `/private/tmp/claude-502/s/192299795534/scratchpad/sock/reset_probe.py`: one Python script in the temp folder of the review session, outside the repository.

No process was left running: the probes started only `cargo` and `python3`, which ended by themselves.

# 117-state-probe-files: notes

## Design 1

Written: `spec.md`, `test-cases.md`, and the section `## 117-state-probe-files` of `docs/open-questions.md` (CA1 to CA10, of which CA1 to CA4 carry a point for the person).

What the design found before it decided:

- The traits of the state store live in `pero-state`, not in `pero-contracts`, and the new trait uses only contract types that exist. No contract change is needed and none is proposed.
- `pero prune` neither looks at nor removes an entry at the top of the data root other than `runs`, `active` and its own `daemon.log` (113, PN5; 230, ON6 and L2). So the new folder `commands` is invisible to it, and its size rule does not count it. No task of `pero-ops` is proposed.
- The wrapper needs a run id, a step key and an attempt for every command, and writes two files under the names it is given, each through a temporary name `.` + name + `.tmp` in the same folder (120, 124). So the id of a place is a `RunId`, and a place can hold four names.
- The private function that reads a step log takes a path (`src/file/logs.rs`, `read`), so the log of a place is read by the reader of 112 with a change of visibility alone.
- The specification of 230 names the task of the file that marks a data root `117-state-root-marker`. On the board that task is 118; 117 is this task. The specification says so in its section 1.

### The prototype

Not product code. `target/design1-117/proto.rs` in the worktree, which git ignores: one file that uses only the standard library, built with `rustc` 1.101.0. It makes its entries below one new folder and removes only what it made there, as the operation it measures. Run once on macOS (APFS) and once in a container on Linux, there on tmpfs, on ext4 and on overlayfs, as an ordinary user. The output of the macOS run:

```
1 mode: wide 755, private 700
2 folder at a folder: Err(AlreadyExists, os Some(17))
2 folder at a file: Err(AlreadyExists, os Some(17))
2 folder at a link to a folder: Err(AlreadyExists, os Some(17)), still link
2 folder at a link to nothing: Err(AlreadyExists, os Some(17)), still link, target nothing(NotFound)
3 rename onto free: Ok; from nothing(NotFound), to folder
3 rename onto an empty folder: Ok; from nothing(NotFound), to folder
3 rename onto a folder with a file: Err(DirectoryNotEmpty, os Some(66)); from folder, to folder
3 rename onto a file: Err(NotADirectory, os Some(20)); from folder, to file(1)
3 rename onto a link to a folder: Err(NotADirectory, os Some(20)); from folder, to link
3 rename onto a link to nothing: Err(NotADirectory, os Some(20)); from folder, to link
4 remove a tree with links: Ok; tree nothing(NotFound), out/keep.txt file(4)
5 remove a tree at a link: Ok; name nothing(NotFound), out folder, out/keep.txt file(4)
6 rename with a held file: Ok
6 write through the handle after the rename: Ok
6 a new file at the old path: Err(NotFound, os Some(2))
6 remove the parked tree: Ok
6 write through the handle after the removal: Ok
6 size through the handle: 15
6 rename of a file to the old path: Err(NotFound, os Some(2))
6 place nothing(NotFound), parked nothing(NotFound)
7 rename of a link: Ok; from nothing(NotFound), to link, out folder
8 folder below a link: Ok; out/made folder
```

The three Linux runs gave the same lines, with two differences that no statement rests on: the wide folder has the bits 775, and the number of the system for `DirectoryNotEmpty` is 39.

### Not run

- No product code was written and no test of the product was run: no `cargo build`, no `cargo test`, no `scripts/check.sh`.
- No wrapper was started. The acceptance cases 44 and 45, which start one, rest on the specifications of 120 to 124 and on reading the public interface of `pero-wrapper` and the harness (`tests/acceptance/src/wrapper.rs`).
- The row “while the wrapper runs” of section 9 of the specification was measured with a plain file handle in the prototype (point 6), not with a wrapper.
- The expected answers of the log cases (21 to 26) rest on reading `src/file/logs.rs`, `LogBudget::take` and `LogHeader::decode`; each of those cases also compares with the answer of `LogStore::read_log` for the same bytes.

## Leftovers

Nothing in the source tree. What this session made and did not remove, because no session of the loop runs `rm`:

- `target/design1-117/` in the worktree `/Users/otiun/Projects/20k_experiment/pero/.worktrees/117-state-probe-files`: `proto.rs`, `proto-mac`, `linux.sh`, `out-mac.txt`, `out-linux.txt`, `rustc-mac.txt`, `docker-volumes.txt`, and `run-mac/` with what the prototype left of its entries. It goes with the worktree.
- The Docker volume `pero-linux-target-117`, made by this session: it holds `/tgt/design1-117/proto`, the Linux build of the prototype.
- In the Docker volume `pero-linux-ext4`: the folder `design1-117/`, with one folder `run-<number>` that the prototype left.
- The container `pero-linux-design1-117-a` was started with `--rm` and is gone.

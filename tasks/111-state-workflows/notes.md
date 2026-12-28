# 111-state-workflows: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 111-state-workflows` of `docs/open-questions.md`.

What was checked, and what was not:

- Nothing was built and no check was run for this design: no prototype, no `cargo` command, no `scripts/check.sh`. The design changes no code.
- The only command besides reading was `shasum -a 256` over the two example texts `Y1` and `Y2` of the specification (section 8), for the two hashes that the examples and the test cases quote.
- The storage facts that the statements rely on were not probed again. They are the ones that the frozen acceptance tests of 110 already fix on both systems: a read below a plain file and a read of a folder are a `StorageError::Read`, a listing of a plain file is a `ListFolder`, a look below a plain file is an `Inspect`, and a write onto a folder is a `Write`.
- The JSON texts of the examples E1, E3 and E4 were written by hand from the form that `StateFile::to_json` gives (pretty JSON with two spaces and one line feed at the end, the members in the order of the type). The cases 9 and 46 compare them with what the store writes, so a slip in an example shows there and is a finding against the specification, not against the code.
- The sizes of the three new error enums were counted from the fields, not measured (decision D21): about 104 bytes at most, the size of `WriteStateError`, below the 128 bytes at which the linter refuses an error of a plain function. If the linter reports one of them all the same, that is a finding for the design, because boxing a field changes what the frozen tests compile against. It is not answered with a lint attribute (CT4).

The split: the listing of the run history is not designed here. Section 12 of the specification suggests `114-state-history` and records, as advice, what this design would have decided for it.

## Leftovers

Three scratch files in the system temporary directory, which only `rm` could remove; they hold the example texts and nothing else:

- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y1.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y2.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/empty.yaml`

Nothing was written under `target/`, and nothing in the worktree outside `tasks/111-state-workflows/` and `docs/open-questions.md`.

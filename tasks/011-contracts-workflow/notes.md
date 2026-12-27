# 011-contracts-workflow: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the assumptions A1 to A23 in `docs/open-questions.md` under `## 011-contracts-workflow`.

How the values were checked. A throwaway implementation of the interface of `spec.md`, section 5, lives outside the tracked tree, in `target/design-probe-011/probe/` of the task worktree: a package of its own with a path dependency on `crates/pero-contracts` and the library versions of `Cargo.lock`. It is a design aid, not a draft of the code: the acceptance test author and the developer work from `spec.md` and `test-cases.md`.

- `src/lib.rs`: the interface, about 730 lines. It passes `cargo clippy` with the workspace deny list and the workspace `clippy.toml`.
- `tests/final.rs`: cases 3 to 75 of `test-cases.md`; the number in a test name is the case number. 46 tests pass.
- `tests/doc_sets.rs`: reads `spec.md` and `test-cases.md` themselves and checks the text as written there: the example of section 3.2, the named documents, the four document sets, the tables of cases 35, 36, 42 and 43, the lists of cases 38 and 44, the JSON texts of case 46, and how every inline document of the case tables reads. 5 tests pass.
- `tests/extra.rs`: the generated schema printed in full, the edge cases of S12, the ASCII table of case 76, and how the default parser options read `yes`, `no`, `0x10` and similar spellings.
- `tests/cases.rs`, `tests/explore.rs`: earlier explorations of `serde-saphyr`, `schemars` and `jsonschema`.

To run it again: `cd target/design-probe-011/probe && cargo test --offline`, then `cargo clean` in that folder.

Facts found on the way that the specification relies on:

- With `serde-saphyr` 3.2.0 and default options a `String` field takes any scalar that is not null as its text, a derived struct does not read from a YAML sequence, and a typed error is wrapped: `error.without_snippet()` gives `serde_saphyr::Error::SerdeUnknownField { field, expected, location }`.
- With the same options `yes`, `no`, `on`, `off`, `y` and `n` are booleans, also when the document is read into a `serde_json::Value`; `0x10`, `1_000`, `010` and `.5` are numbers. This is why the valid set uses `run: ./y.sh` and not `run: y`.
- `#[schemars(extend("maximum" = …))]` adds the keyword next to the generated ones, also on a field of type `Option<NonZeroU32>`.
- `jsonschema` 0.67.0 with default features off validates draft 2020-12 with local `$ref`s, and its patterns do not match a name with a line feed at the end, as the types do not.

## For the main session

- Types that 012 and 013 may take by path once this task is merged, without a change here: `pero_contracts::workflow::{ParamName, ParamValue, PoolName, SecretName, VarName}`, and `Hook` for the default notifications of a space.
- Shared files: the developer moves the `serde_json` line in `crates/pero-contracts/Cargo.toml` (010 rule K3; 012 may make the same edit), the acceptance test author adds `jsonschema = { workspace = true }` to `tests/acceptance/Cargo.toml`, and both change `Cargo.lock`. `src/lib.rs` is not touched.
- No new task. One open point for the board: no task serves the workflow schema to users yet (assumption A3).

## Scratch files

- `target/design-probe-011/` in the task worktree, ignored by git. Its build output, about 900 MB, was removed with `cargo clean` in `target/design-probe-011/probe`; the sources that remain are about 230 KB. The next `cargo clean` in the worktree removes them with the rest of `target/`. Nothing was written to the system temp directory, and nothing is left that needs `rm`.

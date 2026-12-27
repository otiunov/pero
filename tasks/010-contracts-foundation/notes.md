# 010-contracts-foundation: notes

## Leftovers

Paths that could not be removed without `rm`. Nothing is in the source tree.

- Design review 1: `/private/tmp/claude-502/s/192299795534/scratchpad/dr1/` in the system temp directory, about 90 KB after `cargo clean`. It holds the probe workspace `ws` (three small crates, a copy of the proposed root `Cargo.toml` and `clippy.toml`) and two copies of that `Cargo.toml`. It was used to check the claims of the specification on the pinned toolchain.

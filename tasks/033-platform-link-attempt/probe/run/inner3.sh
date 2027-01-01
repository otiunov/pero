#!/bin/bash
# Design 1 of 033-platform-link-attempt, third run: a call is one attempt, as in the swap
# cases of the design; the swapper in bursts that those cases use, and the swapper that never
# rests beside it.
# Nothing is deleted here but the build output, by cargo clean.
set -u
RUN="$1"
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup PATH=/cargo/bin:$PATH CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=/tgt/u033/t
rustc --version
id -u

echo "=== build the probe"
cargo build --release --offline --locked --manifest-path /src/target/design1-033/probe/Cargo.toml > /tmp/build.log 2>&1 || { echo "BUILD FAILED"; tail -30 /tmp/build.log; exit 4; }
P=/tgt/u033/t/release/probe028
[ -x "$P" ] || { echo "NO PROBE"; exit 5; }

E=/e/design1-033/$RUN
E2=/e2/design1-033/$RUN
mkdir -p "$E" "/t/$RUN" "/tmp/$RUN"
place_of() { case "$1" in e) echo "$E";; t) echo "/t/$RUN";; tmp) echo "/tmp/$RUN";; esac; }
n=0
swap() { # fs layout reader calls paced
  n=$((n+1))
  echo "--- swap on $1"
  case "$2" in
    late-alt|scan-alt)
      PROBE_ALT="$E2/s$n" timeout 900 "$P" swap "$(place_of "$1")/s$n" "$2" "$3" "$4" "$5" 2>&1 ;;
    *)
      timeout 900 "$P" swap "$(place_of "$1")/s$n" "$2" "$3" "$4" "$5" 2>&1 ;;
  esac
  echo "exit $?"
}

echo "=== the change date under a swapper that never rests: two holds with at least two replacements between them"
for fs in e t tmp; do
  echo "--- $fs"
  timeout 600 "$P" premise-back "$(place_of $fs)/pb" 500000 2>&1
  echo "exit $?"
  echo "--- $fs, the folder of the link asked before every hold"
  PROBE_ASK_FOLDER=1 timeout 600 "$P" premise-back "$(place_of $fs)/pbf" 500000 2>&1
  echo "exit $?"
  echo "--- $fs, a hold of a link without a name is made again"
  PROBE_NLINK=1 timeout 600 "$P" premise-back "$(place_of $fs)/pbn" 500000 2>&1
  echo "exit $?"
  echo "--- $fs, both"
  PROBE_NLINK=1 PROBE_ASK_FOLDER=1 timeout 600 "$P" premise-back "$(place_of $fs)/pbb" 500000 2>&1
  echo "exit $?"
done

export PROBE_ATTEMPTS=1

echo "=== a call is one attempt; the swapper in bursts of 1001 moves, with a rest of two calls"
export PROBE_BURST=1001
for fs in e t tmp; do
  swap $fs late-two latect-scan 40000 0
done
swap e scan-plain latect-scan 200000 0
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0
swap t scan-two latect-scan 200000 0

echo "=== a call is one attempt; the swapper never rests"
unset PROBE_BURST
for fs in e t tmp; do
  swap $fs late-two latect-scan 100000 0
done
swap e scan-plain latect-scan 200000 0
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0

echo "=== cargo clean"
cargo clean --manifest-path /src/target/design1-033/probe/Cargo.toml 2>&1
ls -A /tgt/u033
echo "=== done"

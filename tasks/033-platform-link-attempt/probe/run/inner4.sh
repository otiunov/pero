#!/bin/bash
# Design 1 of 033-platform-link-attempt, fourth run: the attempt of the design as it stands
# at the end, with the rule of the link count (a hold whose handle says that its link has no
# name any more is a hold that gave nothing). At rest; against a swapper that never rests,
# with two attempts for a call as in the runs 1 and 2; paced; and with one attempt for a
# call, against the swapper in bursts and the one that never rests.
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
cost() { # fs layout reader calls
  n=$((n+1))
  echo "--- cost on $1"
  timeout 600 "$P" cost "$(place_of "$1")/c$n" "$2" "$3" "$4" 2>&1
  echo "exit $?"
}

export PROBE_NLINK=1

echo "=== nothing moved"
for fs in e t tmp; do
  cost $fs scan-100links latect-scan 5000
done

echo "=== two attempts for a call; the swapper never rests"
swap e late-alt latect-scan 300000 0
swap e late-two latect-scan 300000 0
swap tmp late-two latect-scan 300000 0
swap e late-wide latect-scan 100000 0

echo "=== two attempts for a call; the swapper paced"
swap e late-alt latect-scan 100000 1
swap e late-two latect-scan 100000 1

export PROBE_ATTEMPTS=1

echo "=== a call is one attempt; the swapper in bursts of 1001 moves, with a rest of two calls"
export PROBE_BURST=1001
for fs in e t tmp; do
  swap $fs late-two latect-scan 40000 0
done
swap e scan-plain latect-scan 200000 0
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0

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

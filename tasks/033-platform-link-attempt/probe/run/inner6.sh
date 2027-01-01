#!/bin/bash
# Design 2 of 033-platform-link-attempt, sixth run of the design: the attempt with the rule
# of the link count kept to a link that is not held and will not be (PROBE_NLINK=2, the rule
# of iteration 2), on a volume that this run does not load. At rest; against a swapper that
# never rests and against a paced one, with two attempts for a call; with one attempt for a
# call against the swapper in bursts and the one that never rests, in the layouts of the swap
# cases 20, 21, 23, 25 and 26; and with the change date of every hold cut down to a tick of
# 4 milliseconds (PROBE_TICK_NS, the stand-in of design review 1 for a kernel before 6.13),
# beside the walk of 137 in the same layout.
# Nothing is deleted here but the build output, by cargo clean.
set -u
RUN="$1"
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup PATH=/cargo/bin:$PATH CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=/tgt/u033/t
rustc --version
id -u

echo "=== build the probe"
cargo build --release --offline --locked --manifest-path /src/target/design2-033/probe/Cargo.toml > /tmp/build.log 2>&1 || { echo "BUILD FAILED"; tail -40 /tmp/build.log; exit 4; }
P=/tgt/u033/t/release/probe028
[ -x "$P" ] || { echo "NO PROBE"; exit 5; }

E=/e/design2-033/$RUN
E2=/e2/design2-033/$RUN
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

export PROBE_NLINK=2

echo "=== nothing moved"
for fs in e t tmp; do
  cost $fs scan-100links latect-scan 5000
done

echo "=== two attempts for a call; the swapper paced"
swap e scan-two latect-scan 200000 1
swap t scan-two latect-scan 200000 1
swap tmp scan-two latect-scan 200000 1
swap e scan-alt latect-scan 200000 1
swap e late-two latect-scan 200000 1
swap e late-alt latect-scan 100000 1

echo "=== two attempts for a call; the swapper never rests"
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0
swap e late-two latect-scan 100000 0
swap e late-alt latect-scan 100000 0

export PROBE_ATTEMPTS=1

echo "=== a call is one attempt; the swapper in bursts of 1001 moves, with a rest of two calls"
export PROBE_BURST=1001
swap e scan-plain latect-scan 200000 0
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0
for fs in e t tmp; do
  swap $fs late-two latect-scan 40000 0
done
swap e late-alt latect-scan 40000 0

echo "=== a call is one attempt; the swapper never rests"
unset PROBE_BURST
swap e scan-plain latect-scan 200000 0
swap e scan-two latect-scan 200000 0
swap e scan-alt latect-scan 200000 0
swap e late-alt latect-scan 100000 0

unset PROBE_ATTEMPTS

echo "=== the change date cut to a tick of 4 ms; two attempts for a call; the swapper never rests"
export PROBE_TICK_NS=4000000
swap e late-alt latect-scan 100000 0
swap e late-alt old-scan 100000 0
swap e late-two latect-scan 100000 0
swap e late-two old-scan 100000 0

echo "=== the change date cut to a tick of 4 ms; a call is one attempt; the swapper in bursts"
export PROBE_ATTEMPTS=1
export PROBE_BURST=1001
swap e late-alt latect-scan 40000 0
swap e late-two latect-scan 40000 0
unset PROBE_BURST PROBE_ATTEMPTS PROBE_TICK_NS

echo "=== cargo clean"
cargo clean --manifest-path /src/target/design2-033/probe/Cargo.toml 2>&1
ls -A /tgt/u033
echo "=== done"

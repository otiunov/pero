#!/bin/bash
# Design 2 of 033-platform-link-attempt, fifth run of the design: the paced swapper against
# the attempt while other processes keep the journal of the same ext4 volume busy, each by
# writing one small file of its own again and again and asking for it to be on disk. It is
# the load of the third run of design review 1.
#
# The question of finding 2 of that review: one move of a paced swapper cost both attempts
# of a call when every hold with the link count 0 was made again (PROBE_NLINK=1, the rule of
# iteration 1). Does it under this load here, and does it with the rule kept to a link that
# is not held and will not be (PROBE_NLINK=2, the rule of iteration 2)?
#
# With PROBE_ATTEMPTS=1 a call is one attempt, as a call of case 24 is, and the line "refused
# calls right after a refused call" counts what that case does not allow.
#
# Nothing is deleted here but the build output, by cargo clean. The load ends when the file
# stop-load appears, and by its own time limit. The four small files of the load and that
# file stay in the folder of the run.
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
  echo "--- swap on $1, the rule of the link count ${PROBE_NLINK:-off}, attempts for a call ${PROBE_ATTEMPTS:-2}"
  case "$2" in
    late-alt|scan-alt)
      PROBE_ALT="$E2/s$n" timeout 900 "$P" swap "$(place_of "$1")/s$n" "$2" "$3" "$4" "$5" 2>&1 ;;
    *)
      timeout 900 "$P" swap "$(place_of "$1")/s$n" "$2" "$3" "$4" "$5" 2>&1 ;;
  esac
  echo "exit $?"
}

echo "=== the load: four processes, each writes a small file on the volume and asks for it to be on disk"
for i in 1 2 3 4; do
  timeout 1500 sh -c "while [ ! -e $E/stop-load ]; do dd if=/dev/zero of=$E/load$i bs=4k count=1 conv=fsync 2>/dev/null; done" &
done

echo "=== paced, two links, every link held (the layout of the cases 21 and 24), two attempts for a call"
export PROBE_NLINK=1
swap e scan-two latect-scan 200000 1
swap e scan-two latect-scan 200000 1
export PROBE_NLINK=2
swap e scan-two latect-scan 200000 1
swap e scan-two latect-scan 200000 1
swap e scan-two latect-scan 200000 1

echo "=== the same, a call is one attempt (case 24)"
export PROBE_ATTEMPTS=1
export PROBE_NLINK=1
swap e scan-two latect-scan 200000 1
export PROBE_NLINK=2
swap e scan-two latect-scan 200000 1
swap e scan-two latect-scan 200000 1
swap e scan-two latect-scan 200000 1
unset PROBE_ATTEMPTS

echo "=== paced, one link under two mounts, every link held, two attempts for a call"
export PROBE_NLINK=1
swap e scan-alt latect-scan 200000 1
export PROBE_NLINK=2
swap e scan-alt latect-scan 200000 1

echo "=== paced, every link held, on the overlayfs of the container"
export PROBE_NLINK=1
swap tmp scan-two latect-scan 200000 1
export PROBE_NLINK=2
swap tmp scan-two latect-scan 200000 1

echo "=== paced, two links behind 41 links (no moving link is held), two attempts for a call"
export PROBE_NLINK=2
swap e late-two latect-scan 200000 1
swap e late-two latect-scan 200000 1
export PROBE_NLINK=1
swap e late-two latect-scan 200000 1

echo "=== paced, one link under two mounts behind 41 links, two attempts for a call"
export PROBE_NLINK=2
swap e late-alt latect-scan 200000 1

echo "=== paced, two links behind 41 links, a call is one attempt"
export PROBE_ATTEMPTS=1
swap e late-two latect-scan 200000 1
unset PROBE_ATTEMPTS

echo "=== the load ends"
touch "$E/stop-load"
wait

echo "=== cargo clean"
cargo clean --manifest-path /src/target/design2-033/probe/Cargo.toml 2>&1
ls -A /tgt/u033
echo "=== done"

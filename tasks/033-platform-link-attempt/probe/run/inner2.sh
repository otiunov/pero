#!/bin/bash
# Design 1 of 033-platform-link-attempt, second run: the change date of a link that comes
# back under its number, the two moving links with links at rest between them in the order
# of the records, and the file handle that identifies only.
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
mkdir -p "$E" "/t/$RUN" "/tmp/$RUN"
place_of() { case "$1" in e) echo "$E";; t) echo "/t/$RUN";; tmp) echo "/tmp/$RUN";; esac; }

echo "=== the premise of a file handle, with the handle that identifies only where the plain one is refused"
for fs in e tmp; do
  echo "--- $fs"
  PROBE_FID=1 timeout 600 "$P" premise-handle "$(place_of $fs)/ph" 200000 2>&1
  echo "exit $?"
done

echo "=== the premise of the change date: only every second and every fourth link is asked"
for fs in e t tmp; do
  for every in 2 4; do
    echo "--- $fs, every $every"
    PROBE_FID=1 PROBE_ASK_EVERY=$every timeout 600 "$P" premise-handle "$(place_of $fs)/pd$every" 400000 2>&1
    echo "exit $?"
  done
done

E2=/e2/design1-033/$RUN
n=0
swap() { # fs layout reader calls paced
  n=$((n+1))
  echo "--- swap on $1, PROBE_WIDE=${PROBE_WIDE:-60}"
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

echo "=== nothing moved: number and text, and with the change date"
for fs in e t tmp; do
  for reader in late-scan latect-scan; do
    cost $fs scan-100links $reader 5000
  done
done

echo "=== one link under two mounts, behind 41 links, with the change date; and the walk of 137"
swap e late-alt latect-scan 300000 0
swap e late-alt latect-scan 100000 1
swap e late-alt old-scan 200000 0
swap e late-two old-scan 200000 0
swap tmp late-two old-scan 200000 0

echo "=== the layout of run 1 that gave a mix on overlayfs, again"
swap tmp late-two late-scan 300000 0
swap tmp late-two latect-scan 300000 0
PROBE_FID=1 swap tmp late-two latefh-scan 300000 0
swap e late-two latect-scan 300000 0

echo "=== two moving links with 60 links at rest between them, behind 41 links"
for reader in new2-scan late-scan latect-scan latefh-scan; do
  swap e late-wide $reader 100000 0
done
swap t late-wide late-scan 100000 0
swap tmp late-wide late-scan 60000 0
swap tmp late-wide latect-scan 60000 0
PROBE_FID=1 swap tmp late-wide latefh-scan 60000 0

echo "=== the same with 300 links at rest between them"
export PROBE_WIDE=300
for reader in late-scan latect-scan; do
  swap e late-wide $reader 30000 0
done

echo "=== 9 999 links, with the text of a record at its own length, and once with its buffer kept"
export PROBE_N=9999 PROBE_FDS=1
for reader in old-scan late-scan latect-scan; do
  cost e scan-n $reader 20
done
PROBE_KEEP_BUFFER=1 cost e scan-n late-scan 20
cost t scan-n late-scan 20

echo "=== cargo clean"
cargo clean --manifest-path /src/target/design1-033/probe/Cargo.toml 2>&1
ls -A /tgt/u033
echo "=== done"

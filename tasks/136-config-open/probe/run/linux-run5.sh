#!/bin/bash
# Design of 136-config-open, the fifth probe run on Linux: the name is the entry itself, swapped by hard links.
# chain of links, a look by the system in front of the walk, and the remedy without a decoy.
# Same container layout as linux-run1.sh. Setup as the root of the container, probes as pero.
set -u
S=/src/target/design1-136
exec > $S/out/linux-run5.log 2>&1
date -u
uname -srm; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
chown pero /tgt /t
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design1-136
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release >$S/out/linux-build5.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build5.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run5.txt
: > $R
run() { echo "--- $*" >> $R; timeout 1200 $P "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== the entry itself, swapped by hard links" >> $R
for place in /e /t; do
  run hard $place $((4*M)) --reader walk
  run hard $place $((4*M)) --reader walk --pipe
  run hard $place $((2*M)) --reader look-values
  run hard $place $((2*M)) --reader open
done
run hard /tmp $((2*M)) --reader walk
run hard /tmp $((2*M)) --reader walk --pipe
echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
date -u

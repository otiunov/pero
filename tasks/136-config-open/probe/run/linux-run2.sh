#!/bin/bash
# Design of 136-config-open, the second probe run on Linux: the writer on a named pipe, the
# chain of links, a look by the system in front of the walk, and the remedy without a decoy.
# Same container layout as linux-run1.sh. Setup as the root of the container, probes as pero.
set -u
S=/src/target/design1-136
exec > $S/out/linux-run2.log 2>&1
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
cargo build --release >$S/out/linux-build2.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build2.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run2.txt
: > $R
run() { echo "--- $*" >> $R; timeout 1200 $P "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== the writer on a named pipe" >> $R
for place in /e /t /tmp; do
  for reader in idle open walk-nolook walk; do
    for round in 1 2 3; do run pipe $place 20000 --reader $reader; done
  done
done

echo "=== a chain of links" >> $R
for n in 1 32 33 36 40 41; do run chain /e $n; done

echo "=== the remedy without a decoy, and with a long link text" >> $R
run above /e $((16*M)) --reader walk
run above /e $((8*M)) --reader walk --absolute
run last /e $((4*M)) --reader walk --long

echo "=== a look by the system in front of the walk (the fault S1 in a caller)" >> $R
run above /e $((8*M)) --reader statfirst-walk
run above /e $((8*M)) --reader statfirst-walk --decoy
run above /t $((4*M)) --reader statfirst-walk
echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
date -u

#!/bin/bash
# Design of 136-config-open, the sixth probe run on Linux: the decoy is a folder named `f` in
# the folder that holds the link, so that every walk of the system that goes astray ends in a
# refusal. The three shapes that the swap cases 31 and 36 must catch, and the remedy.
# Same container layout as linux-run1.sh. Setup as the root of the container, probes as pero.
set -u
S=/src/target/design1-136
exec > $S/out/linux-run6.log 2>&1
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
cargo build --release >$S/out/linux-build6.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build6.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run6.txt
: > $R
run() { echo "--- $*" >> $R; timeout 1200 $P "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== a link above the last part, the decoy a folder" >> $R
for round in 1 2 3; do
  run above /e $((8*M)) --reader open --decoy-folder
  run above /e $((8*M)) --reader statfirst-walk --decoy-folder
done
run above /e $((8*M)) --reader open --decoy-folder --absolute
run above /e $((8*M)) --reader statfirst-walk --decoy-folder --absolute
run above /e $((16*M)) --reader walk --decoy-folder
run above /e $((8*M)) --reader walk --decoy-folder --absolute
run above /t $((4*M)) --reader open --decoy-folder
run above /tmp $((4*M)) --reader open --decoy-folder
run above /t $((4*M)) --reader walk --decoy-folder
echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
date -u

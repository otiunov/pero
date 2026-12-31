#!/bin/bash
# Design of 136-config-open, the probe on Linux. Runs inside an ubuntu:26.04 container:
# /src is the task worktree (read-only), /src/target/design1-136 the scratch folder (writable),
# /e an ext4 volume, /t a tmpfs, /tmp the overlay of the container, /tgt a build volume.
# The setup runs as the root of the container; the build and every probe run as the user pero.
set -u
S=/src/target/design1-136
exec > $S/out/linux-run1.log 2>&1
date -u
uname -srm; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
chown pero /tgt /t
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
ls -ld /e /t /tmp /tgt /cargo
cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design1-136
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release >$S/out/linux-build1.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build1.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run1.txt
: > $R
run() { echo "--- $*" >> $R; timeout 1200 $P "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== (a) a link at the last part, as merged (open_regular with Follow)" >> $R
for place in /e /t /tmp; do run last $place $((4*M)) --reader open; done
run last /e $((4*M)) --reader raw
run last /e $((4*M)) --reader open --long
run last /e $((4*M)) --reader readlink

echo "=== (b) a link above the last part, as merged" >> $R
run above /e $((8*M)) --reader open
run above /e $((8*M)) --reader open --decoy
run above /e $((8*M)) --reader open --decoy --absolute
run above /e $((8*M)) --reader stat --decoy
run above /e $((4*M)) --reader list --decoy
run above /e $((8*M)) --reader readlink
for place in /t /tmp; do
  run above $place $((4*M)) --reader open --decoy
  run above $place $((4*M)) --reader open --decoy --absolute
done

echo "=== (c) the remedy: links read in user space, then open_regular with Refuse" >> $R
run above /e $((16*M)) --reader walk --decoy
run above /e $((8*M)) --reader walk --decoy --absolute
run above /e $((4*M)) --reader walk-nolook --decoy
run last /e $((8*M)) --reader walk
for place in /t /tmp; do
  run above $place $((4*M)) --reader walk --decoy
  run last $place $((4*M)) --reader walk
done

echo "=== the other remedy: open, ask the path again, compare" >> $R
run above /e $((8*M)) --reader compare --decoy
run above /t $((4*M)) --reader compare --decoy

echo "=== a link whose old target is removed after the move" >> $R
for place in /e /t; do
  run gone $place $((2*M)) --reader walk1
  run gone $place $((2*M)) --reader walk
  run gone $place $((2*M)) --reader walk1 --paced
  run gone $place $((2*M)) --reader walk --paced
  run gone $place $((2*M)) --reader open --paced
done

echo "=== the cost of one read, nothing moved" >> $R
for place in /e /t /tmp; do
  for reader in open walk walk-nolook; do
    run above $place $((2*M)) --reader $reader --no-swap
  done
done
echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
date -u
